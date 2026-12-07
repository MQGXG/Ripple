use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::cleanup::PendingCleanup;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct PendingCleanupRow {
    id: String,
    relative_path: String,
    reason: Option<String>,
    attempts: i64,
    last_error: Option<String>,
    created_at: String,
}

impl From<PendingCleanupRow> for PendingCleanup {
    fn from(row: PendingCleanupRow) -> Self {
        Self {
            id: row.id,
            relative_path: row.relative_path,
            reason: row.reason,
            attempts: row.attempts,
            last_error: row.last_error,
            created_at: row.created_at,
        }
    }
}

pub struct PendingCleanupRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> PendingCleanupRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn enqueue(&self, item: &PendingCleanup) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::enqueue_in(&mut conn, item).await
    }

    pub async fn enqueue_in(
        conn: &mut SqliteConnection,
        item: &PendingCleanup,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO pending_cleanup
             (id, relative_path, reason, attempts, last_error, created_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&item.id)
        .bind(&item.relative_path)
        .bind(&item.reason)
        .bind(item.attempts)
        .bind(&item.last_error)
        .bind(&item.created_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    #[cfg(test)]
    pub async fn list(&self, limit: i64) -> Result<Vec<PendingCleanup>, AppError> {
        let rows: Vec<PendingCleanupRow> = sqlx::query_as(
            "SELECT id, relative_path, reason, attempts, last_error, created_at
             FROM pending_cleanup ORDER BY created_at ASC, id ASC LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(PendingCleanup::from).collect())
    }

    #[cfg(test)]
    pub async fn delete(&self, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM pending_cleanup WHERE id = ?")
            .bind(id)
            .execute(self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn count(&self) -> Result<i64, AppError> {
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM pending_cleanup")
            .fetch_one(self.pool)
            .await?;

        Ok(count)
    }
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

    fn item(id: &str, path: &str, created_at: &str) -> PendingCleanup {
        PendingCleanup {
            id: id.to_string(),
            relative_path: path.to_string(),
            reason: Some("document_purged".to_string()),
            attempts: 0,
            last_error: Some("access denied".to_string()),
            created_at: created_at.to_string(),
        }
    }

    #[tokio::test]
    async fn enqueues_lists_and_deletes_cleanup_items() {
        let pool = test_pool().await;
        let repo = PendingCleanupRepository::new(&pool);

        repo.enqueue(&item("c1", "attachments/a.png", "2026-01-02T00:00:00Z"))
            .await
            .expect("enqueue 1");
        repo.enqueue(&item("c2", "attachments/b.png", "2026-01-01T00:00:00Z"))
            .await
            .expect("enqueue 2");

        let list = repo.list(10).await.expect("list");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "c2");
        assert_eq!(repo.count().await.expect("count"), 2);

        assert!(repo.delete("c1").await.expect("delete"));
        assert_eq!(repo.count().await.expect("count"), 1);
        assert!(!repo.delete("missing").await.expect("missing"));
    }
}
