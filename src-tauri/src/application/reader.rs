use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::reading::{ReadingProgress, RecentBook};
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::database::repositories::reading_progress_repository::ReadingProgressRepository;

const MAX_LOCATOR_CHARS: usize = 8_192;

pub struct SaveProgressInput {
    pub book_id: String,
    pub locator_json: String,
    pub progress_percent: f64,
}

pub struct ReaderService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ReaderService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn get_progress(&self, book_id: &str) -> Result<Option<ReadingProgress>, AppError> {
        ensure_book_exists(self.pool, book_id).await?;
        ReadingProgressRepository::new(self.pool).get(book_id).await
    }

    pub async fn list_recent(&self, limit: i64) -> Result<Vec<RecentBook>, AppError> {
        let limit = limit.clamp(1, 100);
        ReadingProgressRepository::new(self.pool)
            .list_recent(limit)
            .await
    }

    pub async fn save_progress(
        &self,
        input: SaveProgressInput,
    ) -> Result<ReadingProgress, AppError> {
        let book_id = input.book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let locator = input.locator_json.trim();

        if locator.is_empty() || locator.chars().count() > MAX_LOCATOR_CHARS {
            return Err(invalid_progress("阅读定位为空或过长"));
        }

        serde_json::from_str::<serde_json::Value>(locator)
            .map_err(|_| invalid_progress("阅读定位不是合法 JSON"))?;

        if !input.progress_percent.is_finite() {
            return Err(invalid_progress("阅读进度不是有效数值"));
        }

        let percent = input.progress_percent.clamp(0.0, 1.0);
        let now = Utc::now().to_rfc3339();
        let repository = ReadingProgressRepository::new(self.pool);
        let existing = repository.get(book_id).await?;
        let progress = ReadingProgress {
            id: existing
                .map(|value| value.id)
                .unwrap_or_else(|| Uuid::new_v4().to_string()),
            book_id: book_id.to_string(),
            locator_json: locator.to_string(),
            progress_percent: percent,
            last_read_at: now.clone(),
            updated_at: now,
        };

        repository.upsert(&progress).await?;
        Ok(progress)
    }
}

async fn ensure_book_exists(pool: &SqlitePool, book_id: &str) -> Result<(), AppError> {
    if book_id.trim().is_empty()
        || BookRepository::new(pool)
            .get(book_id.trim())
            .await?
            .is_none()
    {
        return Err(AppError::business(
            "READER_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
    }

    Ok(())
}

fn invalid_progress(message: impl Into<String>) -> AppError {
    AppError::business("READER_INVALID_PROGRESS", message)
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

        sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES ('book-1', '观澜', '[]', 'epub', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");

        pool
    }

    fn input(locator: &str, percent: f64) -> SaveProgressInput {
        SaveProgressInput {
            book_id: "book-1".to_string(),
            locator_json: locator.to_string(),
            progress_percent: percent,
        }
    }

    #[tokio::test]
    async fn saves_and_reads_progress() {
        let pool = test_pool().await;
        let service = ReaderService::new(&pool);

        let saved = service
            .save_progress(input(r#"{"type":"epub","cfi":"epubcfi(/6/2)"}"#, 0.42))
            .await
            .expect("save");

        assert_eq!(saved.book_id, "book-1");
        assert!((saved.progress_percent - 0.42).abs() < f64::EPSILON);

        let loaded = service
            .get_progress("book-1")
            .await
            .expect("get")
            .expect("progress");
        assert_eq!(
            loaded.locator_json,
            r#"{"type":"epub","cfi":"epubcfi(/6/2)"}"#
        );
    }

    #[tokio::test]
    async fn clamps_percent_and_rejects_invalid_locator() {
        let pool = test_pool().await;
        let service = ReaderService::new(&pool);

        let saved = service
            .save_progress(input(r#"{"type":"epub","cfi":"x"}"#, 1.7))
            .await
            .expect("save");
        assert!((saved.progress_percent - 1.0).abs() < f64::EPSILON);

        let error = service
            .save_progress(input("not-json", 0.1))
            .await
            .expect_err("invalid locator");
        assert_eq!(error.code(), "READER_INVALID_PROGRESS");
    }

    #[tokio::test]
    async fn rejects_missing_book() {
        let pool = test_pool().await;
        let service = ReaderService::new(&pool);

        let mut value = input(r#"{"type":"epub","cfi":"x"}"#, 0.1);
        value.book_id = "missing".to_string();

        let error = service.save_progress(value).await.expect_err("missing");
        assert_eq!(error.code(), "READER_BOOK_NOT_FOUND");
    }
}
