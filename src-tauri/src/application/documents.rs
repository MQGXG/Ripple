use chrono::Utc;
use serde_json::Value;
use sqlx::SqlitePool;
use std::collections::HashSet;
use uuid::Uuid;

use crate::application::document_versions::DocumentVersionService;
use crate::domain::document::{
    count_words, document_text, Document, DocumentScope, DocumentStatus, DocumentSummary,
    DocumentTreeItem, DocumentVersion, OutlineDocument, RecentDocument, EMPTY_DOCUMENT_JSON,
};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_asset_repository::DocumentAssetRepository;
use crate::infrastructure::database::repositories::document_folder_repository::DocumentFolderRepository;
use crate::infrastructure::database::repositories::document_repository::{
    DocumentFolderFilter, DocumentRepository,
};
use crate::infrastructure::database::repositories::document_version_repository::DocumentVersionRepository;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

const MAX_TITLE_CHARS: usize = 200;
const MAX_QUERY_CHARS: usize = 100;
const MAX_JSON_BYTES: usize = 10 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 2_000_000;
const DEFAULT_LIMIT: i64 = 200;
const MAX_LIMIT: i64 = 500;
const MAX_TREE_ITEMS: usize = 10_000;
const DEFAULT_TITLE: &str = "无标题文档";

pub struct ListDocumentsInput {
    pub work_id: Option<String>,
    pub folder_id: Option<Option<String>>,
    pub status: Option<String>,
    /// `chapter` 只看章节，`outline` 只看大纲；省略时活动列表为章节、回收站为全部。
    pub scope: Option<String>,
    pub query: Option<String>,
    pub limit: Option<u32>,
}

pub struct ListDocumentTreeInput {
    pub work_id: String,
    pub query: Option<String>,
}

pub struct CreateDocumentInput {
    pub work_id: Option<String>,
    pub title: Option<String>,
    pub folder_id: Option<String>,
    pub content_json: Option<Value>,
}

pub struct UpdateDocumentInput {
    pub id: String,
    pub base_revision: i64,
    pub content_json: Value,
}

pub struct RenameDocumentInput {
    pub id: String,
    pub title: String,
}

pub struct MoveDocumentInput {
    pub id: String,
    pub folder_id: Option<String>,
}

pub struct ReorderDocumentsInput {
    pub work_id: String,
    pub ordered_ids: Vec<String>,
}

pub struct DocumentService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, input: ListDocumentsInput) -> Result<Vec<DocumentSummary>, AppError> {
        let work_id = normalize_optional_id(input.work_id, "作品 ID")?;
        let folder = normalize_folder_filter(input.folder_id)?;
        let status = parse_status(input.status.as_deref())?;
        let scope = parse_scope(input.scope.as_deref())?;
        let query_text = normalize_query(input.query)?;
        let limit = clamp_limit(input.limit);

        DocumentRepository::new(self.pool)
            .list(
                work_id.as_deref(),
                folder.as_filter(),
                status,
                scope,
                query_text.as_deref(),
                limit,
            )
            .await
    }

    /// 首页「继续写作」：最近更新的活动章节。
    pub async fn list_recent(&self, limit: Option<u32>) -> Result<Vec<RecentDocument>, AppError> {
        let limit = limit.unwrap_or(1).clamp(1, 20) as i64;

        DocumentRepository::new(self.pool).list_recent(limit).await
    }

    /// 作品目录的轻量列表，供长作品侧栏与整本导出使用。
    pub async fn tree(
        &self,
        input: ListDocumentTreeInput,
    ) -> Result<Vec<DocumentTreeItem>, AppError> {
        let work_id = normalize_optional_id(Some(input.work_id), "作品 ID")?
            .ok_or_else(|| invalid("作品 ID 不能为空"))?;
        let query_text = normalize_query(input.query)?;

        let items = DocumentRepository::new(self.pool)
            .list_tree(&work_id, query_text.as_deref())
            .await?;

        if items.len() > MAX_TREE_ITEMS {
            return Err(AppError::business(
                "DOCUMENT_TREE_TOO_LARGE",
                "作品章节超过 10000 章，请拆分作品后再打开目录",
            ));
        }

        Ok(items)
    }

    /// 大纲列表：显式分类文档 + 角色设定绑定文档（后者统一归为 character）。
    pub async fn outline(&self, work_id: &str) -> Result<Vec<OutlineDocument>, AppError> {
        let work_id = normalize_id(work_id)?;
        DocumentRepository::new(self.pool)
            .list_outline(&work_id)
            .await
    }

    /// 未删除文档的字数合计。传入作品时只统计该作品。
    pub async fn total_word_count(&self, work_id: Option<&str>) -> Result<i64, AppError> {
        DocumentRepository::new(self.pool)
            .total_word_count(work_id)
            .await
    }

    /// 测试与内部默认路径：不带大纲分类创建普通章节。
    #[cfg(test)]
    pub async fn create(&self, input: CreateDocumentInput) -> Result<Document, AppError> {
        self.create_with_outline_kind(input, None).await
    }

    /// 创建文档并可选写入大纲分类；`None` 表示普通章节。
    pub async fn create_with_outline_kind(
        &self,
        input: CreateDocumentInput,
        outline_kind: Option<String>,
    ) -> Result<Document, AppError> {
        let title = normalize_title(input.title)?;
        let work_id = normalize_optional_id(input.work_id, "作品 ID")?;
        let folder_id = normalize_optional_id(input.folder_id, "文件夹 ID")?;
        let outline_kind = normalize_outline_kind(outline_kind)?;
        ensure_work_exists(self.pool, work_id.as_deref()).await?;
        ensure_folder_matches_work(self.pool, folder_id.as_deref(), work_id.as_deref()).await?;
        let (content_json, content_text, word_count) = match input.content_json {
            Some(value) => normalize_content(value)?,
            None => normalize_empty_content()?,
        };

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let sort_order =
            DocumentRepository::next_sort_order_in(&mut tx, work_id.as_deref()).await?;
        let document = Document {
            id: Uuid::new_v4().to_string(),
            work_id: work_id.clone(),
            folder_id: folder_id.clone(),
            title,
            content_json: content_json.clone(),
            content_text: content_text.clone(),
            word_count,
            revision: 0,
            sort_order,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
        };

        DocumentRepository::create_with_kind_in(&mut tx, &document, outline_kind.as_deref())
            .await?;

        let initial = DocumentVersion {
            id: Uuid::new_v4().to_string(),
            document_id: document.id.clone(),
            version_number: 1,
            content_json,
            content_text,
            change_summary: Some("初始版本".to_string()),
            created_at: now,
        };
        DocumentVersionRepository::create_in(&mut tx, &initial).await?;
        tx.commit().await?;

        DocumentRepository::new(self.pool)
            .get(&document.id)
            .await?
            .ok_or_else(document_not_found)
    }

    pub async fn get(&self, id: &str) -> Result<Document, AppError> {
        let id = normalize_id(id)?;
        DocumentRepository::new(self.pool)
            .get(&id)
            .await?
            .ok_or_else(document_not_found)
    }

    pub async fn update(&self, input: UpdateDocumentInput) -> Result<Document, AppError> {
        let id = normalize_id(&input.id)?;

        if input.base_revision < 0 {
            return Err(invalid("baseRevision 非法"));
        }

        let (content_json, content_text, word_count) = normalize_content(input.content_json)?;
        let repository = DocumentRepository::new(self.pool);
        let existing = repository.get(&id).await?.ok_or_else(document_not_found)?;

        if existing.revision != input.base_revision {
            return Err(revision_conflict(existing.revision));
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let updated = DocumentRepository::update_content_in(
            &mut tx,
            &id,
            input.base_revision,
            &content_json,
            &content_text,
            word_count,
            &now,
        )
        .await?;

        if !updated {
            tx.rollback().await?;
            return Err(update_conflict(self.pool, &id).await);
        }

        tx.commit().await?;

        if let Err(error) = DocumentVersionService::new(self.pool)
            .maybe_auto_snapshot(&id, &content_json, &content_text)
            .await
        {
            tracing::warn!(?error, document_id = %id, "failed to create automatic document version");
        }

        repository.get(&id).await?.ok_or_else(document_not_found)
    }

    pub async fn rename(&self, input: RenameDocumentInput) -> Result<DocumentSummary, AppError> {
        let id = normalize_id(&input.id)?;
        let title = normalize_title(Some(input.title))?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !DocumentRepository::rename_in(&mut tx, &id, &title, &now).await? {
            tx.rollback().await?;
            return Err(document_not_found());
        }

        tx.commit().await?;
        DocumentRepository::new(self.pool)
            .get_summary(&id)
            .await?
            .ok_or_else(document_not_found)
    }

    pub async fn move_to_folder(
        &self,
        input: MoveDocumentInput,
    ) -> Result<DocumentSummary, AppError> {
        let id = normalize_id(&input.id)?;
        let folder_id = normalize_optional_id(input.folder_id, "文件夹 ID")?;
        let document = DocumentRepository::new(self.pool)
            .get(&id)
            .await?
            .ok_or_else(document_not_found)?;

        if let Some(folder_id) = folder_id.as_deref() {
            let folder = DocumentFolderRepository::new(self.pool)
                .get(folder_id)
                .await?
                .ok_or_else(folder_not_found)?;

            if folder.work_id != document.work_id {
                return Err(invalid("文件夹不属于当前作品"));
            }
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !DocumentRepository::move_to_folder_in(&mut tx, &id, folder_id.as_deref(), &now).await? {
            tx.rollback().await?;
            return Err(document_not_found());
        }

        tx.commit().await?;
        DocumentRepository::new(self.pool)
            .get_summary(&id)
            .await?
            .ok_or_else(document_not_found)
    }

    /// 重排当前作品内指定章节。传入顺序会占用这些章节原有的排序槽位。
    pub async fn reorder(&self, input: ReorderDocumentsInput) -> Result<(), AppError> {
        let work_id = normalize_optional_id(Some(input.work_id), "作品 ID")?
            .ok_or_else(|| invalid("作品 ID 不能为空"))?;

        if input.ordered_ids.is_empty() {
            return Err(invalid("章节顺序不能为空"));
        }

        if input.ordered_ids.len() > MAX_LIMIT as usize {
            return Err(invalid("单次最多重排 500 个章节"));
        }

        let mut seen = HashSet::new();
        let mut ordered_ids = Vec::with_capacity(input.ordered_ids.len());

        for id in input.ordered_ids {
            let id = normalize_id(&id)?;

            if !seen.insert(id.clone()) {
                return Err(invalid("章节顺序包含重复项"));
            }

            ordered_ids.push(id);
        }

        let mut tx = self.pool.begin().await?;

        if !DocumentRepository::reorder_in(&mut tx, &work_id, &ordered_ids).await? {
            tx.rollback().await?;
            return Err(invalid("章节不属于当前作品或已删除"));
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !DocumentRepository::soft_delete_in(&mut tx, &id, &now).await? {
            tx.rollback().await?;
            return Err(document_not_found());
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn restore(&self, id: &str) -> Result<Document, AppError> {
        let id = normalize_id(id)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !DocumentRepository::restore_in(&mut tx, &id, &now).await? {
            tx.rollback().await?;
            return Err(document_not_found());
        }

        tx.commit().await?;
        DocumentRepository::new(self.pool)
            .get(&id)
            .await?
            .ok_or_else(document_not_found)
    }

    /// 彻底删除回收站中的文档，并在提交后按引用计数清理图片文件。
    pub async fn purge(&self, id: &str, storage: &StorageLayout) -> Result<(), AppError> {
        let id = normalize_id(id)?;
        let document = DocumentRepository::new(self.pool)
            .get_any(&id)
            .await?
            .ok_or_else(document_not_found)?;

        if document.deleted_at.is_none() {
            return Err(invalid("请先将文档移入回收站"));
        }

        let assets = DocumentAssetRepository::new(self.pool)
            .list_by_document(&id)
            .await?;
        let mut tx = self.pool.begin().await?;
        DocumentVersionRepository::delete_by_document_in(&mut tx, &id).await?;
        DocumentAssetRepository::delete_by_document_in(&mut tx, &id).await?;

        if !DocumentRepository::hard_delete_in(&mut tx, &id).await? {
            tx.rollback().await?;
            return Err(document_not_found());
        }

        tx.commit().await?;

        let asset_repository = DocumentAssetRepository::new(self.pool);
        let storage_service = FileStorageService::new(storage.clone());

        for asset in assets {
            let remaining = match asset_repository.count_by_path(&asset.relative_path).await {
                Ok(count) => count,
                Err(error) => {
                    tracing::warn!(?error, path = %asset.relative_path, "failed to count document asset references");
                    continue;
                }
            };

            if remaining > 0 {
                continue;
            }

            match storage.resolve_in_library(&asset.relative_path) {
                Ok(path) => {
                    if let Err(error) = storage_service
                        .remove_or_queue(self.pool, &path, "document_purged")
                        .await
                    {
                        tracing::warn!(?error, path = %asset.relative_path, "failed to queue document asset cleanup");
                    }
                }
                Err(error) => {
                    tracing::warn!(?error, path = %asset.relative_path, "invalid document asset path");
                }
            }
        }

        Ok(())
    }
}

fn normalize_content(value: Value) -> Result<(String, String, i64), AppError> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid("文档内容必须是 JSON 对象"))?;

    if object.get("type").and_then(Value::as_str) != Some("doc") {
        return Err(invalid("文档内容根节点必须是 doc"));
    }

    if let Some(content) = object.get("content") {
        if !content.is_array() {
            return Err(invalid("文档 content 必须是数组"));
        }
    }

    let content_json =
        serde_json::to_string(&value).map_err(|_| invalid("文档内容不是合法 JSON"))?;

    if content_json.len() > MAX_JSON_BYTES {
        return Err(invalid(format!(
            "文档内容超过 {} MB",
            MAX_JSON_BYTES / 1024 / 1024
        )));
    }

    let content_text = document_text(&value);

    if content_text.chars().count() > MAX_TEXT_CHARS {
        return Err(invalid(format!("文档文本超过 {MAX_TEXT_CHARS} 个字符")));
    }

    let word_count = count_words(&content_text);
    Ok((content_json, content_text, word_count))
}

fn normalize_empty_content() -> Result<(String, String, i64), AppError> {
    let value: Value =
        serde_json::from_str(EMPTY_DOCUMENT_JSON).map_err(|_| invalid("默认文档内容非法"))?;
    normalize_content(value)
}

fn normalize_title(title: Option<String>) -> Result<String, AppError> {
    let Some(title) = title else {
        return Ok(DEFAULT_TITLE.to_string());
    };

    let title = title.trim();

    if title.is_empty() {
        return Ok(DEFAULT_TITLE.to_string());
    }

    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid(format!(
            "文档标题不能超过 {MAX_TITLE_CHARS} 个字符"
        )));
    }

    if title.chars().any(char::is_control) {
        return Err(invalid("文档标题包含控制字符"));
    }

    Ok(title.to_string())
}

/// 大纲分类白名单；空值表示普通章节，`character` 由角色绑定派生，不允许直接写入。
fn normalize_outline_kind(kind: Option<String>) -> Result<Option<String>, AppError> {
    const KINDS: [&str; 5] = ["work", "volume", "chapter", "idea", "other"];

    let Some(kind) = kind else {
        return Ok(None);
    };

    let kind = kind.trim().to_ascii_lowercase();

    if kind.is_empty() {
        return Ok(None);
    }

    if !KINDS.contains(&kind.as_str()) {
        return Err(invalid("大纲分类无效"));
    }

    Ok(Some(kind))
}

fn normalize_id(id: &str) -> Result<String, AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > 64 {
        return Err(invalid("文档 ID 非法"));
    }

    Ok(id.to_string())
}

fn normalize_optional_id(id: Option<String>, field: &str) -> Result<Option<String>, AppError> {
    let Some(id) = id else {
        return Ok(None);
    };

    let id = id.trim();

    if id.is_empty() {
        return Ok(None);
    }

    if id.chars().count() > 64 {
        return Err(invalid(format!("{field} 非法")));
    }

    Ok(Some(id.to_string()))
}

fn normalize_query(query: Option<String>) -> Result<Option<String>, AppError> {
    let Some(query) = query else {
        return Ok(None);
    };

    let query = query.trim();

    if query.is_empty() {
        return Ok(None);
    }

    if query.chars().count() > MAX_QUERY_CHARS {
        return Err(invalid(format!("搜索词不能超过 {MAX_QUERY_CHARS} 个字符")));
    }

    Ok(Some(query.to_string()))
}

fn normalize_folder_filter(
    folder_id: Option<Option<String>>,
) -> Result<DocumentFolderFilterOwned, AppError> {
    match folder_id {
        None => Ok(DocumentFolderFilterOwned::All),
        Some(None) => Ok(DocumentFolderFilterOwned::Ungrouped),
        Some(Some(id)) => {
            let id = id.trim();

            if id.is_empty() {
                return Ok(DocumentFolderFilterOwned::Ungrouped);
            }

            if id.chars().count() > 64 {
                return Err(invalid("文件夹 ID 非法"));
            }

            Ok(DocumentFolderFilterOwned::Folder(id.to_string()))
        }
    }
}

fn parse_status(status: Option<&str>) -> Result<DocumentStatus, AppError> {
    match status.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("active") => Ok(DocumentStatus::Active),
        Some("deleted") => Ok(DocumentStatus::Deleted),
        Some(_) => Err(invalid("文档状态非法")),
    }
}

fn parse_scope(scope: Option<&str>) -> Result<Option<DocumentScope>, AppError> {
    match scope.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(None),
        Some("chapter") => Ok(Some(DocumentScope::Chapter)),
        Some("outline") => Ok(Some(DocumentScope::Outline)),
        Some(_) => Err(invalid("文档范围非法")),
    }
}

fn clamp_limit(limit: Option<u32>) -> i64 {
    match limit {
        Some(value) => i64::from(value).clamp(1, MAX_LIMIT),
        None => DEFAULT_LIMIT,
    }
}

async fn ensure_work_exists(pool: &SqlitePool, work_id: Option<&str>) -> Result<(), AppError> {
    let Some(work_id) = work_id else {
        return Ok(());
    };

    if WriterWorkRepository::new(pool)
        .get_active(work_id)
        .await?
        .is_none()
    {
        return Err(AppError::business(
            "WRITER_WORK_NOT_FOUND",
            "作品不存在或已删除",
        ));
    }

    Ok(())
}

async fn ensure_folder_matches_work(
    pool: &SqlitePool,
    folder_id: Option<&str>,
    work_id: Option<&str>,
) -> Result<(), AppError> {
    let Some(folder_id) = folder_id else {
        return Ok(());
    };

    let folder = DocumentFolderRepository::new(pool)
        .get(folder_id)
        .await?
        .ok_or_else(folder_not_found)?;

    if folder.work_id.as_deref() != work_id {
        return Err(invalid("文件夹不属于当前作品"));
    }

    Ok(())
}

async fn update_conflict(pool: &SqlitePool, document_id: &str) -> AppError {
    match DocumentRepository::new(pool).get_any(document_id).await {
        Ok(Some(document)) if document.deleted_at.is_none() => revision_conflict(document.revision),
        _ => document_not_found(),
    }
}

fn document_not_found() -> AppError {
    AppError::business("DOCUMENT_NOT_FOUND", "文档不存在或已删除")
}

fn folder_not_found() -> AppError {
    AppError::business("DOCUMENT_FOLDER_NOT_FOUND", "文档文件夹不存在")
}

fn revision_conflict(current_revision: i64) -> AppError {
    AppError::business_with_details(
        "DOCUMENT_REVISION_CONFLICT",
        "文档已被其他窗口修改，请重新加载",
        serde_json::json!({ "currentRevision": current_revision }),
    )
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_INVALID_INPUT", message)
}

enum DocumentFolderFilterOwned {
    All,
    Ungrouped,
    Folder(String),
}

impl DocumentFolderFilterOwned {
    fn as_filter(&self) -> DocumentFolderFilter<'_> {
        match self {
            Self::All => DocumentFolderFilter::All,
            Self::Ungrouped => DocumentFolderFilter::Ungrouped,
            Self::Folder(id) => DocumentFolderFilter::Folder(id),
        }
    }
}

#[cfg(test)]
#[path = "documents_tests.rs"]
mod tests;
