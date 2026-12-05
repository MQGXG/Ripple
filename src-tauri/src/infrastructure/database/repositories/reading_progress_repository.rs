use sqlx::SqlitePool;

use crate::domain::reading::ReadingProgress;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct ReadingProgressRow {
    id: String,
    book_id: String,
    locator_json: String,
    progress_percent: f64,
    last_read_at: String,
    updated_at: String,
}

impl From<ReadingProgressRow> for ReadingProgress {
    fn from(row: ReadingProgressRow) -> Self {
        Self {
            id: row.id,
            book_id: row.book_id,
            locator_json: row.locator_json,
            progress_percent: row.progress_percent,
            last_read_at: row.last_read_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct ReadingProgressRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ReadingProgressRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn get(&self, book_id: &str) -> Result<Option<ReadingProgress>, AppError> {
        let row: Option<ReadingProgressRow> = sqlx::query_as(
            "SELECT id, book_id, locator_json, progress_percent, last_read_at, updated_at
             FROM reading_progress
             WHERE book_id = ?",
        )
        .bind(book_id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(ReadingProgress::from))
    }

    /// 按书籍唯一键写入或更新。重复保存不会产生多行记录。
    pub async fn upsert(&self, progress: &ReadingProgress) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO reading_progress
             (id, book_id, locator_json, progress_percent, last_read_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)
             ON CONFLICT(book_id) DO UPDATE SET
                 locator_json = excluded.locator_json,
                 progress_percent = excluded.progress_percent,
                 last_read_at = excluded.last_read_at,
                 updated_at = excluded.updated_at",
        )
        .bind(&progress.id)
        .bind(&progress.book_id)
        .bind(&progress.locator_json)
        .bind(progress.progress_percent)
        .bind(&progress.last_read_at)
        .bind(&progress.updated_at)
        .execute(self.pool)
        .await?;

        Ok(())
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

    async fn seed_book(pool: &SqlitePool) {
        sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES ('book-1', '观澜', '[]', 'epub', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(pool)
        .await
        .expect("seed book");
    }

    fn progress(locator: &str, percent: f64, updated_at: &str) -> ReadingProgress {
        ReadingProgress {
            id: "progress-1".to_string(),
            book_id: "book-1".to_string(),
            locator_json: locator.to_string(),
            progress_percent: percent,
            last_read_at: updated_at.to_string(),
            updated_at: updated_at.to_string(),
        }
    }

    #[tokio::test]
    async fn upserts_single_progress_row() {
        let pool = test_pool().await;
        seed_book(&pool).await;

        let repo = ReadingProgressRepository::new(&pool);
        assert!(repo.get("book-1").await.expect("get").is_none());

        repo.upsert(&progress(
            r#"{"type":"epub","cfi":"a"}"#,
            0.1,
            "2026-01-01T00:00:00Z",
        ))
        .await
        .expect("insert");
        repo.upsert(&progress(
            r#"{"type":"epub","cfi":"b"}"#,
            0.5,
            "2026-01-02T00:00:00Z",
        ))
        .await
        .expect("update");

        let saved = repo.get("book-1").await.expect("get").expect("progress");
        assert_eq!(saved.locator_json, r#"{"type":"epub","cfi":"b"}"#);
        assert!((saved.progress_percent - 0.5).abs() < f64::EPSILON);

        let count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM reading_progress")
            .fetch_one(&pool)
            .await
            .expect("count");
        assert_eq!(count.0, 1);
    }
}
