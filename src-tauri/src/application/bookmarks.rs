use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::bookmark::Bookmark;
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::database::repositories::bookmark_repository::BookmarkRepository;

const MAX_LOCATOR_CHARS: usize = 8_192;
const MAX_LABEL_CHARS: usize = 200;

pub struct CreateBookmarkInput {
    pub book_id: String,
    pub locator_json: String,
    pub label: Option<String>,
}

pub struct BookmarkService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookmarkService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, input: CreateBookmarkInput) -> Result<Bookmark, AppError> {
        let book_id = input.book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let locator = input.locator_json.trim();

        if locator.is_empty() || locator.chars().count() > MAX_LOCATOR_CHARS {
            return Err(invalid("书签定位为空或过长"));
        }

        serde_json::from_str::<serde_json::Value>(locator)
            .map_err(|_| invalid("书签定位不是合法 JSON"))?;

        let bookmark = Bookmark {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.to_string(),
            locator_json: locator.to_string(),
            label: normalize_label(input.label)?,
            created_at: Utc::now().to_rfc3339(),
            deleted_at: None,
        };

        BookmarkRepository::new(self.pool).create(&bookmark).await?;

        Ok(bookmark)
    }

    pub async fn list(&self, book_id: &str) -> Result<Vec<Bookmark>, AppError> {
        let book_id = book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;
        BookmarkRepository::new(self.pool)
            .list_by_book(book_id)
            .await
    }

    pub async fn delete(&self, book_id: &str, bookmark_id: &str) -> Result<(), AppError> {
        let book_id = book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let deleted = BookmarkRepository::new(self.pool)
            .soft_delete(book_id, bookmark_id.trim(), &Utc::now().to_rfc3339())
            .await?;

        if !deleted {
            return Err(AppError::business(
                "BOOKMARK_NOT_FOUND",
                "书签不存在或已删除",
            ));
        }

        Ok(())
    }
}

async fn ensure_book_exists(pool: &SqlitePool, book_id: &str) -> Result<(), AppError> {
    if book_id.is_empty() || BookRepository::new(pool).get(book_id).await?.is_none() {
        return Err(AppError::business(
            "BOOKMARK_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
    }

    Ok(())
}

fn normalize_label(label: Option<String>) -> Result<Option<String>, AppError> {
    let Some(label) = label else {
        return Ok(None);
    };

    let label = label.trim();

    if label.is_empty() {
        return Ok(None);
    }

    if label.chars().count() > MAX_LABEL_CHARS {
        return Err(invalid(format!("书签标签超过 {MAX_LABEL_CHARS} 个字符")));
    }

    Ok(Some(label.to_string()))
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("BOOKMARK_INVALID_INPUT", message)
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

    fn input(locator: &str) -> CreateBookmarkInput {
        CreateBookmarkInput {
            book_id: "book-1".to_string(),
            locator_json: locator.to_string(),
            label: Some(" 第一章 ".to_string()),
        }
    }

    #[tokio::test]
    async fn creates_lists_and_deletes_bookmark() {
        let pool = test_pool().await;
        let service = BookmarkService::new(&pool);

        let bookmark = service
            .create(input(r#"{"type":"epub","cfi":"x"}"#))
            .await
            .expect("create");
        assert_eq!(bookmark.label.as_deref(), Some("第一章"));

        let list = service.list("book-1").await.expect("list");
        assert_eq!(list.len(), 1);

        service
            .delete("book-1", &bookmark.id)
            .await
            .expect("delete");
        assert!(service.list("book-1").await.expect("list").is_empty());
    }

    #[tokio::test]
    async fn rejects_invalid_locator_and_missing_book() {
        let pool = test_pool().await;
        let service = BookmarkService::new(&pool);

        let error = service
            .create(input("not-json"))
            .await
            .expect_err("invalid locator");
        assert_eq!(error.code(), "BOOKMARK_INVALID_INPUT");

        let mut value = input(r#"{"type":"epub","cfi":"x"}"#);
        value.book_id = "missing".to_string();
        let error = service.create(value).await.expect_err("missing book");
        assert_eq!(error.code(), "BOOKMARK_BOOK_NOT_FOUND");
    }

    #[tokio::test]
    async fn deleting_missing_bookmark_reports_not_found() {
        let pool = test_pool().await;
        let service = BookmarkService::new(&pool);

        let error = service
            .delete("book-1", "missing")
            .await
            .expect_err("missing");
        assert_eq!(error.code(), "BOOKMARK_NOT_FOUND");
    }
}
