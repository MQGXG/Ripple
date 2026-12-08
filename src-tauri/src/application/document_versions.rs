use chrono::{DateTime, Utc};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::document_history::HistorySettings;
use crate::domain::document::{count_words, Document, DocumentVersion, DocumentVersionSummary};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::database::repositories::document_version_repository::DocumentVersionRepository;

const MAX_SUMMARY_CHARS: usize = 200;
const DEFAULT_VERSION_LIMIT: i64 = 50;
const MAX_VERSION_LIMIT: i64 = 100;

pub struct CreateManualVersionInput {
    pub document_id: String,
    pub base_revision: i64,
    pub change_summary: Option<String>,
}

pub struct RestoreVersionInput {
    pub document_id: String,
    pub version_id: String,
    pub base_revision: i64,
}

pub struct DocumentVersionService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentVersionService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        document_id: &str,
        limit: Option<u32>,
    ) -> Result<Vec<DocumentVersionSummary>, AppError> {
        let document_id = normalize_id(document_id)?;
        ensure_document_active(self.pool, &document_id).await?;
        let limit = clamp_limit(limit);

        DocumentVersionRepository::new(self.pool)
            .list(&document_id, limit)
            .await
    }

    /// 读取版本全文；允许读取已删除文档的历史版本。
    pub async fn get_detail(
        &self,
        document_id: &str,
        version_id: &str,
    ) -> Result<DocumentVersion, AppError> {
        let document_id = normalize_id(document_id)?;
        let version_id = normalize_id(version_id)?;

        DocumentVersionRepository::new(self.pool)
            .get(&version_id)
            .await?
            .filter(|version| version.document_id == document_id)
            .ok_or_else(version_not_found)
    }

    pub async fn create_manual(
        &self,
        input: CreateManualVersionInput,
    ) -> Result<DocumentVersionSummary, AppError> {
        let document_id = normalize_id(&input.document_id)?;
        let summary = normalize_summary(input.change_summary)?;
        let document = ensure_document_active(self.pool, &document_id).await?;

        if document.revision != input.base_revision {
            return Err(revision_conflict(document.revision));
        }

        let settings = HistorySettings::load(self.pool).await;

        let mut tx = self.pool.begin().await?;
        let number =
            DocumentVersionRepository::next_version_number_in(&mut tx, &document_id).await?;
        let version = DocumentVersion {
            id: Uuid::new_v4().to_string(),
            document_id: document_id.clone(),
            version_number: number,
            content_json: document.content_json,
            content_text: document.content_text,
            change_summary: Some(summary),
            created_at: Utc::now().to_rfc3339(),
        };

        DocumentVersionRepository::create_in(&mut tx, &version).await?;
        DocumentVersionRepository::prune_in(
            &mut tx,
            &document_id,
            settings.auto_retention,
            settings.manual_retention,
        )
        .await?;
        tx.commit().await?;

        DocumentVersionRepository::new(self.pool)
            .get_summary(&version.id)
            .await?
            .ok_or_else(version_not_found)
    }

    pub async fn restore(&self, input: RestoreVersionInput) -> Result<Document, AppError> {
        let document_id = normalize_id(&input.document_id)?;
        let version_id = normalize_id(&input.version_id)?;
        let document = ensure_document_active(self.pool, &document_id).await?;

        if document.revision != input.base_revision {
            return Err(revision_conflict(document.revision));
        }

        let version = DocumentVersionRepository::new(self.pool)
            .get(&version_id)
            .await?
            .filter(|version| version.document_id == document_id)
            .ok_or_else(version_not_found)?;

        let settings = HistorySettings::load(self.pool).await;
        let now = Utc::now().to_rfc3339();
        let word_count = count_words(&version.content_text);
        let mut tx = self.pool.begin().await?;

        // 恢复会覆盖当前正文。先在同一个事务里保存当前内容，
        // 避免用户恢复旧版本后无法找回恢复前的正文。
        if document.content_json != version.content_json {
            let number =
                DocumentVersionRepository::next_version_number_in(&mut tx, &document_id).await?;
            let snapshot = DocumentVersion {
                id: Uuid::new_v4().to_string(),
                document_id: document_id.clone(),
                version_number: number,
                content_json: document.content_json.clone(),
                content_text: document.content_text.clone(),
                change_summary: Some("恢复前自动快照".to_string()),
                created_at: now.clone(),
            };
            DocumentVersionRepository::create_in(&mut tx, &snapshot).await?;
        }

        if !DocumentRepository::update_content_in(
            &mut tx,
            &document_id,
            input.base_revision,
            &version.content_json,
            &version.content_text,
            word_count,
            &now,
        )
        .await?
        {
            tx.rollback().await?;
            return Err(update_conflict(self.pool, &document_id).await);
        }

        let number =
            DocumentVersionRepository::next_version_number_in(&mut tx, &document_id).await?;
        let restored = DocumentVersion {
            id: Uuid::new_v4().to_string(),
            document_id: document_id.clone(),
            version_number: number,
            content_json: version.content_json,
            content_text: version.content_text,
            change_summary: Some(format!("恢复自版本 {}", version.version_number)),
            created_at: now,
        };
        DocumentVersionRepository::create_in(&mut tx, &restored).await?;
        DocumentVersionRepository::prune_in(
            &mut tx,
            &document_id,
            settings.auto_retention,
            settings.manual_retention,
        )
        .await?;
        tx.commit().await?;

        DocumentRepository::new(self.pool)
            .get(&document_id)
            .await?
            .ok_or_else(document_not_found)
    }

    /// 保存成功后尝试生成自动快照；失败由调用方记录警告，不影响正文保存。
    pub(crate) async fn maybe_auto_snapshot(
        &self,
        document_id: &str,
        content_json: &str,
        content_text: &str,
    ) -> Result<(), AppError> {
        let repository = DocumentVersionRepository::new(self.pool);
        let settings = HistorySettings::load(self.pool).await;

        if let Some(latest) = repository.latest_version(document_id).await? {
            if latest.content_json == content_json {
                return Ok(());
            }
        }

        let last_auto = repository.latest_auto_created_at(document_id).await?;
        let now = Utc::now();
        if !is_auto_snapshot_due(last_auto.as_deref(), &now, settings.auto_snapshot_minutes) {
            return Ok(());
        }

        let mut tx = self.pool.begin().await?;
        let number =
            DocumentVersionRepository::next_version_number_in(&mut tx, document_id).await?;
        let version = DocumentVersion {
            id: Uuid::new_v4().to_string(),
            document_id: document_id.to_string(),
            version_number: number,
            content_json: content_json.to_string(),
            content_text: content_text.to_string(),
            change_summary: None,
            created_at: now.to_rfc3339(),
        };

        DocumentVersionRepository::create_in(&mut tx, &version).await?;
        DocumentVersionRepository::prune_in(
            &mut tx,
            document_id,
            settings.auto_retention,
            settings.manual_retention,
        )
        .await?;
        tx.commit().await?;

        Ok(())
    }
}

fn is_auto_snapshot_due(
    last_auto: Option<&str>,
    now: &DateTime<Utc>,
    interval_minutes: i64,
) -> bool {
    let Some(last_auto) = last_auto else {
        return true;
    };

    let Ok(last_auto) = DateTime::parse_from_rfc3339(last_auto) else {
        return true;
    };

    now.signed_duration_since(last_auto.with_timezone(&Utc))
        .num_minutes()
        >= interval_minutes
}

fn normalize_summary(summary: Option<String>) -> Result<String, AppError> {
    let Some(summary) = summary else {
        return Ok("手动快照".to_string());
    };

    let summary = summary.trim();

    if summary.is_empty() {
        return Ok("手动快照".to_string());
    }

    if summary.chars().count() > MAX_SUMMARY_CHARS {
        return Err(invalid(format!(
            "版本说明不能超过 {MAX_SUMMARY_CHARS} 个字符"
        )));
    }

    if summary.chars().any(char::is_control) {
        return Err(invalid("版本说明包含控制字符"));
    }

    Ok(summary.to_string())
}

fn clamp_limit(limit: Option<u32>) -> i64 {
    match limit {
        Some(value) => i64::from(value).clamp(1, MAX_VERSION_LIMIT),
        None => DEFAULT_VERSION_LIMIT,
    }
}

async fn ensure_document_active(
    pool: &SqlitePool,
    document_id: &str,
) -> Result<Document, AppError> {
    DocumentRepository::new(pool)
        .get(document_id)
        .await?
        .ok_or_else(document_not_found)
}

async fn update_conflict(pool: &SqlitePool, document_id: &str) -> AppError {
    match DocumentRepository::new(pool).get_any(document_id).await {
        Ok(Some(document)) if document.deleted_at.is_none() => revision_conflict(document.revision),
        _ => document_not_found(),
    }
}

fn normalize_id(id: &str) -> Result<String, AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > 64 {
        return Err(invalid("文档或版本 ID 非法"));
    }

    Ok(id.to_string())
}

fn document_not_found() -> AppError {
    AppError::business("DOCUMENT_NOT_FOUND", "文档不存在或已删除")
}

fn version_not_found() -> AppError {
    AppError::business("DOCUMENT_VERSION_NOT_FOUND", "文档版本不存在")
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document::{Document, EMPTY_DOCUMENT_JSON};
    use sqlx::sqlite::SqlitePoolOptions;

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

    async fn seed_document(pool: &SqlitePool) -> Document {
        let document = Document {
            id: "doc-1".to_string(),
            work_id: None,
            folder_id: None,
            title: "文档".to_string(),
            content_json: EMPTY_DOCUMENT_JSON.to_string(),
            content_text: String::new(),
            word_count: 0,
            revision: 0,
            sort_order: 0,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            deleted_at: None,
        };
        DocumentRepository::new(pool)
            .create(&document)
            .await
            .expect("seed document");
        document
    }

    #[tokio::test]
    async fn creates_lists_and_restores_versions() {
        let pool = test_pool().await;
        seed_document(&pool).await;
        let service = DocumentVersionService::new(&pool);

        let snapshot = service
            .create_manual(CreateManualVersionInput {
                document_id: "doc-1".to_string(),
                base_revision: 0,
                change_summary: None,
            })
            .await
            .expect("manual snapshot");
        assert_eq!(snapshot.change_summary.as_deref(), Some("手动快照"));
        assert!(!snapshot.is_auto);

        let list = service.list("doc-1", Some(10)).await.expect("list");
        assert_eq!(list.len(), 1);

        let detail = service
            .get_detail("doc-1", &snapshot.id)
            .await
            .expect("detail");
        assert_eq!(detail.id, snapshot.id);
        assert_eq!(detail.content_json, EMPTY_DOCUMENT_JSON);

        let error = service
            .get_detail("other-doc", &snapshot.id)
            .await
            .expect_err("wrong document");
        assert_eq!(error.code(), "DOCUMENT_VERSION_NOT_FOUND");

        let restored = service
            .restore(RestoreVersionInput {
                document_id: "doc-1".to_string(),
                version_id: snapshot.id,
                base_revision: 0,
            })
            .await
            .expect("restore");
        assert_eq!(restored.revision, 1);

        let list = service.list("doc-1", Some(10)).await.expect("list");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].change_summary.as_deref(), Some("恢复自版本 1"));
    }

    #[tokio::test]
    async fn auto_snapshot_is_throttled_and_skips_identical_content() {
        let pool = test_pool().await;
        seed_document(&pool).await;
        let service = DocumentVersionService::new(&pool);

        service
            .maybe_auto_snapshot("doc-1", "{\"type\":\"doc\",\"content\":[]}", "")
            .await
            .expect("first snapshot");
        let list = service.list("doc-1", Some(10)).await.expect("list");
        assert_eq!(list.len(), 1);
        assert!(list[0].is_auto);

        service
            .maybe_auto_snapshot("doc-1", "{\"type\":\"doc\",\"content\":[]}", "")
            .await
            .expect("identical content");
        let list = service.list("doc-1", Some(10)).await.expect("list");
        assert_eq!(list.len(), 1);

        service
            .maybe_auto_snapshot(
                "doc-1",
                "{\"type\":\"doc\",\"content\":[{\"type\":\"paragraph\"}]}",
                "",
            )
            .await
            .expect("throttled");
        let list = service.list("doc-1", Some(10)).await.expect("list");
        assert_eq!(list.len(), 1);
    }

    #[tokio::test]
    async fn restore_snapshots_current_content_before_overwriting() {
        let pool = test_pool().await;
        seed_document(&pool).await;
        let service = DocumentVersionService::new(&pool);

        let snapshot = service
            .create_manual(CreateManualVersionInput {
                document_id: "doc-1".to_string(),
                base_revision: 0,
                change_summary: Some("版本 1".to_string()),
            })
            .await
            .expect("manual snapshot");

        let current_json = serde_json::json!({
            "type": "doc",
            "content": [{
                "type": "paragraph",
                "content": [{ "type": "text", "text": "当前内容" }]
            }]
        })
        .to_string();
        let current_text = "当前内容";
        let mut tx = pool.begin().await.expect("transaction");
        assert!(DocumentRepository::update_content_in(
            &mut tx,
            "doc-1",
            0,
            &current_json,
            current_text,
            count_words(current_text),
            "2026-01-02T00:00:00Z",
        )
        .await
        .expect("update current content"));
        tx.commit().await.expect("commit");

        let restored = service
            .restore(RestoreVersionInput {
                document_id: "doc-1".to_string(),
                version_id: snapshot.id,
                base_revision: 1,
            })
            .await
            .expect("restore");

        assert_eq!(restored.revision, 2);
        assert_eq!(restored.content_text, "");

        let list = service.list("doc-1", Some(10)).await.expect("list");
        assert_eq!(list.len(), 3);
        assert_eq!(list[0].change_summary.as_deref(), Some("恢复自版本 1"));
        assert_eq!(list[1].change_summary.as_deref(), Some("恢复前自动快照"));
        assert_eq!(list[2].change_summary.as_deref(), Some("版本 1"));

        let detail = service
            .get_detail("doc-1", &list[1].id)
            .await
            .expect("snapshot detail");
        assert_eq!(detail.content_json, current_json);
        assert_eq!(detail.content_text, current_text);
    }

    #[tokio::test]
    async fn rejects_stale_revision_and_unknown_version() {
        let pool = test_pool().await;
        seed_document(&pool).await;
        let service = DocumentVersionService::new(&pool);

        let error = service
            .create_manual(CreateManualVersionInput {
                document_id: "doc-1".to_string(),
                base_revision: 9,
                change_summary: None,
            })
            .await
            .expect_err("stale");
        assert_eq!(error.code(), "DOCUMENT_REVISION_CONFLICT");

        let error = service
            .restore(RestoreVersionInput {
                document_id: "doc-1".to_string(),
                version_id: "missing".to_string(),
                base_revision: 0,
            })
            .await
            .expect_err("missing");
        assert_eq!(error.code(), "DOCUMENT_VERSION_NOT_FOUND");
    }
}
