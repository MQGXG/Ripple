use chrono::Utc;
use serde_json::Value;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::document_versions::DocumentVersionService;
use crate::domain::document::{
    count_words, document_text, Document, DocumentStatus, DocumentSummary, DocumentVersion,
    EMPTY_DOCUMENT_JSON,
};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_asset_repository::DocumentAssetRepository;
use crate::infrastructure::database::repositories::document_folder_repository::DocumentFolderRepository;
use crate::infrastructure::database::repositories::document_repository::{
    DocumentFolderFilter, DocumentRepository,
};
use crate::infrastructure::database::repositories::document_version_repository::DocumentVersionRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

const MAX_TITLE_CHARS: usize = 200;
const MAX_QUERY_CHARS: usize = 100;
const MAX_JSON_BYTES: usize = 10 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 2_000_000;
const DEFAULT_LIMIT: i64 = 200;
const MAX_LIMIT: i64 = 500;
const DEFAULT_TITLE: &str = "无标题文档";

pub struct ListDocumentsInput {
    pub folder_id: Option<Option<String>>,
    pub status: Option<String>,
    pub query: Option<String>,
    pub limit: Option<u32>,
}

pub struct CreateDocumentInput {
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

pub struct DocumentService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, input: ListDocumentsInput) -> Result<Vec<DocumentSummary>, AppError> {
        let folder = normalize_folder_filter(input.folder_id)?;
        let status = parse_status(input.status.as_deref())?;
        let query_text = normalize_query(input.query)?;
        let limit = clamp_limit(input.limit);

        DocumentRepository::new(self.pool)
            .list(folder.as_filter(), status, query_text.as_deref(), limit)
            .await
    }

    pub async fn create(&self, input: CreateDocumentInput) -> Result<Document, AppError> {
        let title = normalize_title(input.title)?;
        let folder_id = normalize_optional_id(input.folder_id, "文件夹 ID")?;
        ensure_folder_exists(self.pool, folder_id.as_deref()).await?;
        let (content_json, content_text, word_count) = match input.content_json {
            Some(value) => normalize_content(value)?,
            None => normalize_empty_content()?,
        };

        let now = Utc::now().to_rfc3339();
        let document = Document {
            id: Uuid::new_v4().to_string(),
            folder_id: folder_id.clone(),
            title,
            content_json: content_json.clone(),
            content_text: content_text.clone(),
            word_count,
            revision: 0,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
        };

        let mut tx = self.pool.begin().await?;
        DocumentRepository::create_in(&mut tx, &document).await?;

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
        ensure_folder_exists(self.pool, folder_id.as_deref()).await?;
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

fn clamp_limit(limit: Option<u32>) -> i64 {
    match limit {
        Some(value) => i64::from(value).clamp(1, MAX_LIMIT),
        None => DEFAULT_LIMIT,
    }
}

async fn ensure_folder_exists(pool: &SqlitePool, folder_id: Option<&str>) -> Result<(), AppError> {
    let Some(folder_id) = folder_id else {
        return Ok(());
    };

    if DocumentFolderRepository::new(pool)
        .get(folder_id)
        .await?
        .is_none()
    {
        return Err(AppError::business(
            "DOCUMENT_FOLDER_NOT_FOUND",
            "文档文件夹不存在",
        ));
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
mod tests {
    use super::*;
    use crate::application::document_folders::{CreateDocumentFolderInput, DocumentFolderService};
    use crate::domain::document::DocumentAsset;
    use serde_json::json;
    use sqlx::sqlite::SqlitePoolOptions;
    use std::fs;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memory database");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations");

        pool
    }

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-documents-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    fn content(text: &str) -> Value {
        json!({
            "type": "doc",
            "content": [{
                "type": "paragraph",
                "content": [{ "type": "text", "text": text }]
            }]
        })
    }

    #[tokio::test]
    async fn creates_lists_updates_and_auto_snapshots() {
        let pool = test_pool().await;
        let folder = DocumentFolderService::new(&pool)
            .create(CreateDocumentFolderInput {
                name: "写作".to_string(),
                parent_id: None,
            })
            .await
            .expect("folder");
        let service = DocumentService::new(&pool);

        let created = service
            .create(CreateDocumentInput {
                title: Some("  第一篇文章  ".to_string()),
                folder_id: Some(folder.id.clone()),
                content_json: Some(content("你好 world")),
            })
            .await
            .expect("create");
        assert_eq!(created.title, "第一篇文章");
        assert_eq!(created.folder_id.as_deref(), Some(folder.id.as_str()));
        assert_eq!(created.content_text, "你好 world");
        assert_eq!(created.word_count, 3);
        assert_eq!(created.revision, 0);

        let list = service
            .list(ListDocumentsInput {
                folder_id: Some(Some(folder.id.clone())),
                status: None,
                query: None,
                limit: Some(10),
            })
            .await
            .expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].preview, "你好 world");

        let searched = service
            .list(ListDocumentsInput {
                folder_id: None,
                status: None,
                query: Some("第一".to_string()),
                limit: Some(10),
            })
            .await
            .expect("search");
        assert_eq!(searched.len(), 1);

        let updated = service
            .update(UpdateDocumentInput {
                id: created.id.clone(),
                base_revision: 0,
                content_json: content("新的内容"),
            })
            .await
            .expect("update");
        assert_eq!(updated.revision, 1);
        assert_eq!(updated.content_text, "新的内容");

        let error = service
            .update(UpdateDocumentInput {
                id: created.id.clone(),
                base_revision: 0,
                content_json: content("旧 revision"),
            })
            .await
            .expect_err("conflict");
        assert_eq!(error.code(), "DOCUMENT_REVISION_CONFLICT");
        match error {
            AppError::Business {
                details: Some(details),
                ..
            } => assert_eq!(details["currentRevision"], 1),
            _ => panic!("conflict should carry details"),
        }

        let versions = DocumentVersionRepository::new(&pool)
            .list(&created.id, 10)
            .await
            .expect("versions");
        assert_eq!(versions.len(), 2);
        assert!(versions[0].is_auto);
        assert_eq!(versions[1].change_summary.as_deref(), Some("初始版本"));
    }

    #[tokio::test]
    async fn moves_renames_deletes_restores_and_purges_document() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let folder = DocumentFolderService::new(&pool)
            .create(CreateDocumentFolderInput {
                name: "文件夹".to_string(),
                parent_id: None,
            })
            .await
            .expect("folder");
        let service = DocumentService::new(&pool);

        let created = service
            .create(CreateDocumentInput {
                title: Some("待移动".to_string()),
                folder_id: None,
                content_json: Some(content("内容")),
            })
            .await
            .expect("create");

        let moved = service
            .move_to_folder(MoveDocumentInput {
                id: created.id.clone(),
                folder_id: Some(folder.id.clone()),
            })
            .await
            .expect("move");
        assert_eq!(moved.folder_id.as_deref(), Some(folder.id.as_str()));

        let renamed = service
            .rename(RenameDocumentInput {
                id: created.id.clone(),
                title: "改名".to_string(),
            })
            .await
            .expect("rename");
        assert_eq!(renamed.title, "改名");

        let relative = "attachments/a.png";
        let path = layout.resolve_in_library(relative).expect("path");
        fs::create_dir_all(path.parent().expect("parent")).expect("dir");
        fs::write(&path, b"png").expect("file");
        DocumentAssetRepository::new(&pool)
            .create(&DocumentAsset {
                id: "asset-1".to_string(),
                document_id: created.id.clone(),
                relative_path: relative.to_string(),
                mime_type: Some("image/png".to_string()),
                created_at: "2026-01-01T00:00:00Z".to_string(),
            })
            .await
            .expect("asset");

        let error = service
            .purge(&created.id, &layout)
            .await
            .expect_err("active purge");
        assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");

        service.delete(&created.id).await.expect("delete");
        let active = service
            .list(ListDocumentsInput {
                folder_id: None,
                status: None,
                query: None,
                limit: Some(10),
            })
            .await
            .expect("active");
        assert!(active.is_empty());
        let deleted = service
            .list(ListDocumentsInput {
                folder_id: None,
                status: Some("deleted".to_string()),
                query: None,
                limit: Some(10),
            })
            .await
            .expect("deleted");
        assert_eq!(deleted.len(), 1);

        service.restore(&created.id).await.expect("restore");
        service.delete(&created.id).await.expect("delete again");
        service.purge(&created.id, &layout).await.expect("purge");

        assert!(!path.exists());
        assert!(DocumentRepository::new(&pool)
            .get_any(&created.id)
            .await
            .expect("get")
            .is_none());
        assert_eq!(
            DocumentAssetRepository::new(&pool)
                .count_by_path(relative)
                .await
                .expect("count"),
            0
        );
        assert_eq!(
            DocumentVersionRepository::new(&pool)
                .list(&created.id, 10)
                .await
                .expect("versions")
                .len(),
            0
        );

        let _ = fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn rejects_invalid_content_title_and_missing_folder() {
        let pool = test_pool().await;
        let service = DocumentService::new(&pool);

        let error = service
            .create(CreateDocumentInput {
                title: None,
                folder_id: None,
                content_json: Some(json!({ "type": "paragraph" })),
            })
            .await
            .expect_err("bad content");
        assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");

        let error = service
            .create(CreateDocumentInput {
                title: Some("长".repeat(201)),
                folder_id: None,
                content_json: None,
            })
            .await
            .expect_err("bad title");
        assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");

        let error = service
            .create(CreateDocumentInput {
                title: None,
                folder_id: Some("missing".to_string()),
                content_json: None,
            })
            .await
            .expect_err("missing folder");
        assert_eq!(error.code(), "DOCUMENT_FOLDER_NOT_FOUND");
    }
}
