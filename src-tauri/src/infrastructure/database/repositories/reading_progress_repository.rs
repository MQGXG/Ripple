use sqlx::SqlitePool;

use crate::domain::reading::{ReadingProgress, RecentBook};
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

#[derive(sqlx::FromRow)]
struct RecentBookRow {
    book_id: String,
    title: String,
    source_format: String,
    progress_percent: f64,
    last_read_at: String,
}

impl From<RecentBookRow> for RecentBook {
    fn from(row: RecentBookRow) -> Self {
        Self {
            book_id: row.book_id,
            title: row.title,
            source_format: row.source_format,
            progress_percent: row.progress_percent,
            last_read_at: row.last_read_at,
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

    /// 最近阅读：只返回未删除书籍，按最后阅读时间倒序。
    pub async fn list_recent(&self, limit: i64) -> Result<Vec<RecentBook>, AppError> {
        let rows: Vec<RecentBookRow> = sqlx::query_as(
            "SELECT b.id AS book_id, b.title, b.source_format,
                    p.progress_percent, p.last_read_at
             FROM reading_progress p
             JOIN books b ON b.id = p.book_id
             WHERE b.deleted_at IS NULL
             ORDER BY p.last_read_at DESC
             LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(RecentBook::from).collect())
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

    async fn seed_book_with_id(pool: &SqlitePool, id: &str) {
        sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES (?, '观澜', '[]', 'epub', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .bind(id)
        .execute(pool)
        .await
        .expect("seed book");
    }

    async fn seed_book(pool: &SqlitePool) {
        seed_book_with_id(pool, "book-1").await;
    }

    fn progress_for(
        book_id: &str,
        locator: &str,
        percent: f64,
        updated_at: &str,
    ) -> ReadingProgress {
        ReadingProgress {
            id: format!("progress-{book_id}"),
            book_id: book_id.to_string(),
            locator_json: locator.to_string(),
            progress_percent: percent,
            last_read_at: updated_at.to_string(),
            updated_at: updated_at.to_string(),
        }
    }

    fn progress(locator: &str, percent: f64, updated_at: &str) -> ReadingProgress {
        progress_for("book-1", locator, percent, updated_at)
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

    #[tokio::test]
    async fn lists_recent_books_by_last_read() {
        let pool = test_pool().await;
        seed_book_with_id(&pool, "book-1").await;
        seed_book_with_id(&pool, "book-2").await;

        let repo = ReadingProgressRepository::new(&pool);
        repo.upsert(&progress_for(
            "book-1",
            r#"{"type":"epub","cfi":"a"}"#,
            0.2,
            "2026-01-01T00:00:00Z",
        ))
        .await
        .expect("progress 1");
        repo.upsert(&progress_for(
            "book-2",
            r#"{"type":"epub","cfi":"b"}"#,
            0.6,
            "2026-01-02T00:00:00Z",
        ))
        .await
        .expect("progress 2");

        let recent = repo.list_recent(10).await.expect("recent");
        assert_eq!(recent.len(), 2);
        assert_eq!(recent[0].book_id, "book-2");
        assert_eq!(recent[1].book_id, "book-1");
    }
}
