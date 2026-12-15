use std::collections::BTreeMap;

use chrono::Utc;
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::infrastructure::database::repositories::app_settings_repository::AppSettingsRepository;

/// 前端设置的统一命名前缀；`app_settings` 中其他前缀（如 `reader.background`）不对外暴露。
pub const SETTINGS_PREFIX: &str = "ui.";

/// 允许前端写入的设置键白名单，避免任意键污染数据库。
pub const ALLOWED_KEYS: [&str; 15] = [
    "ui.appearance",
    "ui.reader.preferences",
    "ui.reader.chapterRules",
    "ui.reader.companion.alwaysOnTop",
    "ui.reader.companion.skipTaskbar",
    "ui.reader.companion.dimOnLeave",
    "ui.writer.typography",
    "ui.writer.sidebarFolds",
    "ui.writer.view",
    "ui.writer.feedback",
    "ui.writer.dailyGoal",
    "ui.writer.sensitiveWords",
    "ui.writer.lastDocuments",
    "ui.backup",
    "ui.history",
];

const MAX_KEY_CHARS: usize = 64;
const MAX_VALUE_BYTES: usize = 64 * 1024;

/// 前端设置的读写服务。值统一为 JSON 文本，由前端负责结构归一化。
pub struct SettingsService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> SettingsService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn get_all(&self) -> Result<BTreeMap<String, String>, AppError> {
        let rows = AppSettingsRepository::new(self.pool)
            .list_by_prefix(SETTINGS_PREFIX)
            .await?;

        Ok(rows.into_iter().collect())
    }

    pub async fn set(&self, key: &str, value_json: &str) -> Result<(), AppError> {
        validate_key(key)?;
        validate_value(value_json)?;

        AppSettingsRepository::new(self.pool)
            .set(key, value_json, &Utc::now().to_rfc3339())
            .await
    }
}

fn validate_key(key: &str) -> Result<(), AppError> {
    if key.chars().count() > MAX_KEY_CHARS {
        return Err(invalid("设置键过长"));
    }

    if !ALLOWED_KEYS.contains(&key) {
        return Err(invalid("不支持的设置键"));
    }

    Ok(())
}

fn validate_value(value_json: &str) -> Result<(), AppError> {
    if value_json.len() > MAX_VALUE_BYTES {
        return Err(invalid("设置值过大"));
    }

    serde_json::from_str::<serde_json::Value>(value_json)
        .map_err(|_| invalid("设置值必须是合法 JSON"))?;

    Ok(())
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("SETTINGS_INVALID_INPUT", message)
}

#[cfg(test)]
mod tests {
    use super::*;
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

    #[tokio::test]
    async fn returns_only_ui_prefixed_settings() {
        let pool = test_pool().await;
        let repository = AppSettingsRepository::new(&pool);
        repository
            .set(
                "ui.appearance",
                r#"{"theme":"dark"}"#,
                "2026-01-01T00:00:00Z",
            )
            .await
            .expect("ui setting");
        repository
            .set("reader.background", "{}", "2026-01-01T00:00:00Z")
            .await
            .expect("internal setting");

        let values = SettingsService::new(&pool)
            .get_all()
            .await
            .expect("load settings");

        assert_eq!(values.len(), 1);
        assert_eq!(
            values.get("ui.appearance").map(String::as_str),
            Some(r#"{"theme":"dark"}"#)
        );
    }

    #[tokio::test]
    async fn rejects_unknown_key_and_invalid_json() {
        let pool = test_pool().await;
        let service = SettingsService::new(&pool);

        let error = service
            .set("ui.unknown", "true")
            .await
            .expect_err("unknown key");
        assert_eq!(error.code(), "SETTINGS_INVALID_INPUT");

        let error = service
            .set("ui.appearance", "not-json")
            .await
            .expect_err("invalid json");
        assert_eq!(error.code(), "SETTINGS_INVALID_INPUT");
    }

    #[tokio::test]
    async fn saves_allowed_key() {
        let pool = test_pool().await;
        let service = SettingsService::new(&pool);

        service
            .set("ui.reader.companion.alwaysOnTop", "false")
            .await
            .expect("save");
        service
            .set("ui.writer.typography", r#"{"contentWidth":1100}"#)
            .await
            .expect("save writer typography");
        service
            .set("ui.writer.view", r#"{"showSystemTime":true}"#)
            .await
            .expect("save writer view");
        service
            .set("ui.writer.dailyGoal", "4000")
            .await
            .expect("save writer daily goal");
        service
            .set("ui.writer.sensitiveWords", r#"{"enabled":false}"#)
            .await
            .expect("save writer sensitive words");
        service
            .set("ui.writer.feedback", r#"{"soundEnabled":true}"#)
            .await
            .expect("save writer feedback");
        service
            .set("ui.writer.lastDocuments", r#"{"work-1":"doc-1"}"#)
            .await
            .expect("save writer last documents");

        let values = service.get_all().await.expect("load");
        assert_eq!(
            values
                .get("ui.reader.companion.alwaysOnTop")
                .map(String::as_str),
            Some("false")
        );
        assert_eq!(
            values.get("ui.writer.typography").map(String::as_str),
            Some(r#"{"contentWidth":1100}"#)
        );
        assert_eq!(
            values.get("ui.writer.view").map(String::as_str),
            Some(r#"{"showSystemTime":true}"#)
        );
        assert_eq!(
            values.get("ui.writer.dailyGoal").map(String::as_str),
            Some("4000")
        );
        assert_eq!(
            values.get("ui.writer.sensitiveWords").map(String::as_str),
            Some(r#"{"enabled":false}"#)
        );
        assert_eq!(
            values.get("ui.writer.feedback").map(String::as_str),
            Some(r#"{"soundEnabled":true}"#)
        );
        assert_eq!(
            values.get("ui.writer.lastDocuments").map(String::as_str),
            Some(r#"{"work-1":"doc-1"}"#)
        );
    }
}
