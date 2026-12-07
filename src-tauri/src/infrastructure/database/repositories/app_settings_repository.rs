use sqlx::SqlitePool;

use crate::error::AppError;

/// `app_settings` 的键值读写。值统一是 JSON 文本。
pub struct AppSettingsRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> AppSettingsRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn get(&self, key: &str) -> Result<Option<String>, AppError> {
        let value =
            sqlx::query_scalar::<_, String>("SELECT value_json FROM app_settings WHERE key = ?")
                .bind(key)
                .fetch_optional(self.pool)
                .await?;

        Ok(value)
    }

    /// 按前缀读取键值，用于批量加载前端设置。
    pub async fn list_by_prefix(&self, prefix: &str) -> Result<Vec<(String, String)>, AppError> {
        let rows = sqlx::query_as::<_, (String, String)>(
            "SELECT key, value_json FROM app_settings
             WHERE substr(key, 1, length(?)) = ?",
        )
        .bind(prefix)
        .bind(prefix)
        .fetch_all(self.pool)
        .await?;

        Ok(rows)
    }

    pub async fn set(&self, key: &str, value_json: &str, updated_at: &str) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO app_settings (key, value_json, updated_at)
             VALUES (?, ?, ?)
             ON CONFLICT(key) DO UPDATE SET
               value_json = excluded.value_json,
               updated_at = excluded.updated_at",
        )
        .bind(key)
        .bind(value_json)
        .bind(updated_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn delete(&self, key: &str) -> Result<(), AppError> {
        sqlx::query("DELETE FROM app_settings WHERE key = ?")
            .bind(key)
            .execute(self.pool)
            .await?;

        Ok(())
    }
}
