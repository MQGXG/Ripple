use chrono::{Duration, Utc};
use serde::Deserialize;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::infrastructure::database::repositories::app_settings_repository::AppSettingsRepository;
use crate::infrastructure::database::repositories::document_version_repository::DocumentVersionRepository;

/// `ui.history` 设置键，与前端 `SettingsKeys.history` 保持一致。
pub const HISTORY_SETTINGS_KEY: &str = "ui.history";

const DEFAULT_AUTO_INTERVAL_MINUTES: i64 = 10;
const DEFAULT_AUTO_RETENTION: i64 = 20;
const DEFAULT_MANUAL_RETENTION: i64 = 50;
const DEFAULT_MAX_BYTES: i64 = 200 * 1024 * 1024;

const MIN_AUTO_INTERVAL_MINUTES: i64 = 1;
const MAX_AUTO_INTERVAL_MINUTES: i64 = 1440;
const MIN_RETENTION: i64 = 1;
const MAX_RETENTION: i64 = 5000;
const MIN_MAX_BYTES: i64 = 1024 * 1024;
const MAX_MAX_BYTES: i64 = 10 * 1024 * 1024 * 1024;
const MAX_CLEANUP_DAYS: i64 = 3650;

/// 历史备份偏好。字段缺失时使用默认值，前端负责结构归一化。
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistorySettings {
    #[serde(default = "default_auto_interval")]
    pub auto_snapshot_minutes: i64,
    #[serde(default = "default_auto_retention")]
    pub auto_retention: i64,
    #[serde(default = "default_manual_retention")]
    pub manual_retention: i64,
    #[serde(default = "default_max_bytes")]
    pub max_bytes: i64,
}

impl Default for HistorySettings {
    fn default() -> Self {
        Self {
            auto_snapshot_minutes: default_auto_interval(),
            auto_retention: default_auto_retention(),
            manual_retention: default_manual_retention(),
            max_bytes: default_max_bytes(),
        }
    }
}

impl HistorySettings {
    /// 加载并收敛设置；读取或解析失败时回落到默认值，避免阻塞自动快照。
    pub async fn load(pool: &SqlitePool) -> Self {
        let raw = AppSettingsRepository::new(pool)
            .get(HISTORY_SETTINGS_KEY)
            .await
            .ok()
            .flatten();

        let parsed = raw.and_then(|value| serde_json::from_str::<HistorySettings>(&value).ok());

        parsed.unwrap_or_default().normalized()
    }

    fn normalized(mut self) -> Self {
        self.auto_snapshot_minutes = clamp(
            self.auto_snapshot_minutes,
            MIN_AUTO_INTERVAL_MINUTES,
            MAX_AUTO_INTERVAL_MINUTES,
        );
        self.auto_retention = clamp(self.auto_retention, MIN_RETENTION, MAX_RETENTION);
        self.manual_retention = clamp(self.manual_retention, MIN_RETENTION, MAX_RETENTION);
        self.max_bytes = clamp(self.max_bytes, MIN_MAX_BYTES, MAX_MAX_BYTES);
        self
    }
}

/// 全库与当前章节的版本占用统计。字节按 JSON/文本长度估算，不含 SQLite 页开销。
#[derive(Debug, Clone, Default)]
pub struct HistoryStats {
    pub total_count: i64,
    pub total_bytes: i64,
    pub auto_count: i64,
    pub manual_count: i64,
    pub document_count: i64,
    pub document_bytes: i64,
    pub document_auto_count: i64,
    pub document_manual_count: i64,
    pub oldest_at: Option<String>,
    pub newest_at: Option<String>,
}

pub struct CleanupInput {
    pub scope: String,
    pub document_id: Option<String>,
    pub older_than_days: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct CleanupResult {
    pub removed: u64,
    pub freed_bytes: i64,
}

pub struct DocumentHistoryService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentHistoryService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn stats(&self, document_id: Option<&str>) -> Result<HistoryStats, AppError> {
        let repository = DocumentVersionRepository::new(self.pool);
        let total = repository.stats(None).await?;

        let document_id = document_id.map(str::trim).filter(|id| !id.is_empty());

        let document_stats = match document_id {
            Some(id) => Some(repository.stats(Some(id)).await?),
            None => None,
        };

        Ok(HistoryStats {
            total_count: total.total_count,
            total_bytes: total.total_bytes,
            auto_count: total.auto_count,
            manual_count: total.manual_count,
            document_count: document_stats.as_ref().map_or(0, |row| row.total_count),
            document_bytes: document_stats.as_ref().map_or(0, |row| row.total_bytes),
            document_auto_count: document_stats.as_ref().map_or(0, |row| row.auto_count),
            document_manual_count: document_stats.as_ref().map_or(0, |row| row.manual_count),
            oldest_at: total.oldest_at,
            newest_at: total.newest_at,
        })
    }

    /// 只清理自动版本；手动/恢复版本不会被删除，且每章最新一条版本始终保留。
    pub async fn cleanup(&self, input: CleanupInput) -> Result<CleanupResult, AppError> {
        let document_id = match input.scope.as_str() {
            "document" => {
                let id = input
                    .document_id
                    .as_deref()
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .ok_or_else(|| invalid("缺少章节 ID"))?;

                if id.chars().count() > 64 {
                    return Err(invalid("章节 ID 非法"));
                }

                Some(id.to_string())
            }
            "olderThan" | "all" => None,
            _ => return Err(invalid("不支持的清理范围")),
        };

        let cutoff = match input.scope.as_str() {
            "olderThan" => {
                let days = input
                    .older_than_days
                    .unwrap_or(30)
                    .clamp(1, MAX_CLEANUP_DAYS);
                Some((Utc::now() - Duration::days(days)).to_rfc3339())
            }
            _ => None,
        };

        let mut tx = self.pool.begin().await?;
        let (removed, freed_bytes) = DocumentVersionRepository::cleanup_auto_in(
            &mut tx,
            document_id.as_deref(),
            cutoff.as_deref(),
        )
        .await?;
        tx.commit().await?;

        Ok(CleanupResult {
            removed,
            freed_bytes,
        })
    }
}

fn clamp(value: i64, min: i64, max: i64) -> i64 {
    value.clamp(min, max)
}

fn default_auto_interval() -> i64 {
    DEFAULT_AUTO_INTERVAL_MINUTES
}

fn default_auto_retention() -> i64 {
    DEFAULT_AUTO_RETENTION
}

fn default_manual_retention() -> i64 {
    DEFAULT_MANUAL_RETENTION
}

fn default_max_bytes() -> i64 {
    DEFAULT_MAX_BYTES
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_INVALID_INPUT", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document::Document;
    use crate::domain::document::{DocumentVersion, EMPTY_DOCUMENT_JSON};
    use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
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

    async fn seed_document(pool: &SqlitePool, id: &str) {
        DocumentRepository::new(pool)
            .create(&Document {
                id: id.to_string(),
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
            })
            .await
            .expect("seed document");
    }

    fn version(id: &str, number: i64, summary: Option<&str>) -> DocumentVersion {
        DocumentVersion {
            id: id.to_string(),
            document_id: "doc-1".to_string(),
            version_number: number,
            content_json: EMPTY_DOCUMENT_JSON.to_string(),
            content_text: format!("内容 {number}"),
            change_summary: summary.map(str::to_string),
            created_at: format!("2026-01-{:02}T00:00:00Z", number.clamp(1, 28)),
        }
    }

    #[tokio::test]
    async fn loads_settings_with_defaults_and_clamps() {
        let pool = test_pool().await;

        let defaults = HistorySettings::load(&pool).await;
        assert_eq!(
            defaults.auto_snapshot_minutes,
            DEFAULT_AUTO_INTERVAL_MINUTES
        );
        assert_eq!(defaults.auto_retention, DEFAULT_AUTO_RETENTION);
        assert_eq!(defaults.manual_retention, DEFAULT_MANUAL_RETENTION);
        assert_eq!(defaults.max_bytes, DEFAULT_MAX_BYTES);

        AppSettingsRepository::new(&pool)
            .set(
                HISTORY_SETTINGS_KEY,
                r#"{"autoSnapshotMinutes":0,"autoRetention":99999,"manualRetention":0,"maxBytes":1}"#,
                "2026-01-01T00:00:00Z",
            )
            .await
            .expect("save settings");

        let settings = HistorySettings::load(&pool).await;
        assert_eq!(settings.auto_snapshot_minutes, MIN_AUTO_INTERVAL_MINUTES);
        assert_eq!(settings.auto_retention, MAX_RETENTION);
        assert_eq!(settings.manual_retention, MIN_RETENTION);
        assert_eq!(settings.max_bytes, MIN_MAX_BYTES);
    }

    #[tokio::test]
    async fn counts_total_and_document_bytes() {
        let pool = test_pool().await;
        seed_document(&pool, "doc-1").await;
        let repository = DocumentVersionRepository::new(&pool);

        repository
            .create(&version("v1", 1, Some("初始版本")))
            .await
            .expect("v1");
        repository
            .create(&version("v2", 2, None))
            .await
            .expect("v2");

        let stats = DocumentHistoryService::new(&pool)
            .stats(Some("doc-1"))
            .await
            .expect("stats");

        assert_eq!(stats.total_count, 2);
        assert_eq!(stats.auto_count, 1);
        assert_eq!(stats.manual_count, 1);
        assert_eq!(stats.document_count, 2);
        assert_eq!(stats.document_auto_count, 1);
        assert!(stats.total_bytes > 0);
        assert_eq!(stats.total_bytes, stats.document_bytes);
        assert_eq!(stats.oldest_at.as_deref(), Some("2026-01-01T00:00:00Z"));
        assert_eq!(stats.newest_at.as_deref(), Some("2026-01-02T00:00:00Z"));
    }

    #[tokio::test]
    async fn cleanup_only_removes_auto_versions_and_keeps_latest() {
        let pool = test_pool().await;
        seed_document(&pool, "doc-1").await;
        let repository = DocumentVersionRepository::new(&pool);

        repository
            .create(&version("v1", 1, None))
            .await
            .expect("v1");
        repository
            .create(&version("v2", 2, None))
            .await
            .expect("v2");
        repository
            .create(&version("v3", 3, Some("手动快照")))
            .await
            .expect("v3");

        let result = DocumentHistoryService::new(&pool)
            .cleanup(CleanupInput {
                scope: "document".to_string(),
                document_id: Some("doc-1".to_string()),
                older_than_days: None,
            })
            .await
            .expect("cleanup");

        // 删除 v1、v2 两个自动版本；v3 是本章最新版本被保留。
        assert_eq!(result.removed, 2);
        assert!(result.freed_bytes > 0);

        let remaining = repository.list("doc-1", 100).await.expect("list");
        assert_eq!(remaining.len(), 1);
        assert!(remaining.iter().any(|item| item.id == "v3"));
    }

    #[tokio::test]
    async fn cleanup_rejects_unknown_scope_and_missing_document() {
        let pool = test_pool().await;
        let service = DocumentHistoryService::new(&pool);

        let error = service
            .cleanup(CleanupInput {
                scope: "unknown".to_string(),
                document_id: None,
                older_than_days: None,
            })
            .await
            .expect_err("unknown scope");
        assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");

        let error = service
            .cleanup(CleanupInput {
                scope: "document".to_string(),
                document_id: None,
                older_than_days: None,
            })
            .await
            .expect_err("missing document");
        assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");
    }
}
