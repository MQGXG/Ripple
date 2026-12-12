use std::path::Path;

use sqlx::SqlitePool;

/// 备份相关的数据库维护操作。SQL 保持在 repository 层，application 只负责编排。
pub struct BackupRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BackupRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    /// 使用 SQLite `VACUUM INTO` 生成一致性快照，避免直接复制 WAL 状态下的数据库文件。
    pub async fn snapshot_into(&self, target: &Path) -> Result<(), sqlx::Error> {
        let target_text = target.to_string_lossy().into_owned();

        sqlx::query("VACUUM INTO ?")
            .bind(target_text)
            .execute(self.pool)
            .await?;

        Ok(())
    }

    pub async fn schema_version(&self) -> Result<Option<String>, sqlx::Error> {
        let row: Option<(String,)> =
            sqlx::query_as("SELECT value FROM schema_metadata WHERE key = 'schema_version'")
                .fetch_optional(self.pool)
                .await?;

        Ok(row.map(|(value,)| value))
    }
}
