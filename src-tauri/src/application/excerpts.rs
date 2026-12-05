use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::excerpt::Excerpt;
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::database::repositories::excerpt_repository::ExcerptRepository;

const MAX_CONTENT_CHARS: usize = 20_000;
const MAX_NOTE_CHARS: usize = 4_000;
const MAX_LOCATOR_CHARS: usize = 8_192;
const DEFAULT_LIMIT: i64 = 100;
const MAX_LIMIT: i64 = 200;

pub struct CreateExcerptInput {
    pub book_id: String,
    pub locator_json: String,
    pub content: String,
    pub note: Option<String>,
}

pub struct ExcerptService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ExcerptService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, input: CreateExcerptInput) -> Result<Excerpt, AppError> {
        let book_id = input.book_id.trim();
        ensure_book_exists(self.pool, book_id).await?;

        let locator = input.locator_json.trim();

        if locator.is_empty() || locator.chars().count() > MAX_LOCATOR_CHARS {
            return Err(invalid("摘录定位为空或过长"));
        }

        serde_json::from_str::<serde_json::Value>(locator)
            .map_err(|_| invalid("摘录定位不是合法 JSON"))?;

        let content = input.content.trim();

        if content.is_empty() {
            return Err(invalid("摘录内容不能为空"));
        }

        if content.chars().count() > MAX_CONTENT_CHARS {
            return Err(invalid(format!("摘录内容超过 {MAX_CONTENT_CHARS} 个字符")));
        }

        let now = Utc::now().to_rfc3339();
        let excerpt = Excerpt {
            id: Uuid::new_v4().to_string(),
            book_id: Some(book_id.to_string()),
            document_id: None,
            chapter_id: None,
            locator_json: Some(locator.to_string()),
            content: content.to_string(),
            note: normalize_note(input.note)?,
            book_title: None,
            book_format: None,
            created_at: now.clone(),
            updated_at: now,
            deleted_at: None,
        };

        ExcerptRepository::new(self.pool).create(&excerpt).await?;

        ExcerptRepository::new(self.pool)
            .get(book_id, &excerpt.id)
            .await?
            .ok_or_else(|| AppError::business("EXCERPT_NOT_FOUND", "摘录不存在或已删除"))
    }

    pub async fn list(
        &self,
        book_id: Option<&str>,
        limit: Option<u32>,
    ) -> Result<Vec<Excerpt>, AppError> {
        let limit = clamp_limit(limit);
        let book_id = book_id.map(str::trim).filter(|value| !value.is_empty());

        if let Some(book_id) = book_id {
            ensure_id(book_id, "书籍 ID")?;
        }

        ExcerptRepository::new(self.pool).list(book_id, limit).await
    }

    pub async fn update_note(
        &self,
        book_id: &str,
        excerpt_id: &str,
        note: Option<String>,
    ) -> Result<Excerpt, AppError> {
        let book_id = book_id.trim();
        let excerpt_id = excerpt_id.trim();
        ensure_id(book_id, "书籍 ID")?;
        ensure_id(excerpt_id, "摘录 ID")?;

        let updated = ExcerptRepository::new(self.pool)
            .update_note(
                book_id,
                excerpt_id,
                normalize_note(note)?.as_deref(),
                &Utc::now().to_rfc3339(),
            )
            .await?;

        if !updated {
            return Err(AppError::business(
                "EXCERPT_NOT_FOUND",
                "摘录不存在或已删除",
            ));
        }

        ExcerptRepository::new(self.pool)
            .get(book_id, excerpt_id)
            .await?
            .ok_or_else(|| AppError::business("EXCERPT_NOT_FOUND", "摘录不存在或已删除"))
    }

    pub async fn delete(&self, book_id: &str, excerpt_id: &str) -> Result<(), AppError> {
        let book_id = book_id.trim();
        let excerpt_id = excerpt_id.trim();
        ensure_id(book_id, "书籍 ID")?;
        ensure_id(excerpt_id, "摘录 ID")?;

        let deleted = ExcerptRepository::new(self.pool)
            .soft_delete(book_id, excerpt_id, &Utc::now().to_rfc3339())
            .await?;

        if !deleted {
            return Err(AppError::business(
                "EXCERPT_NOT_FOUND",
                "摘录不存在或已删除",
            ));
        }

        Ok(())
    }
}

async fn ensure_book_exists(pool: &SqlitePool, book_id: &str) -> Result<(), AppError> {
    ensure_id(book_id, "书籍 ID")?;

    if BookRepository::new(pool).get(book_id).await?.is_none() {
        return Err(AppError::business(
            "EXCERPT_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
    }

    Ok(())
}

fn ensure_id(id: &str, field: &str) -> Result<(), AppError> {
    if id.is_empty() {
        return Err(invalid(format!("{field} 不能为空")));
    }

    if id.chars().count() > 64 {
        return Err(invalid(format!("{field} 过长")));
    }

    Ok(())
}

fn normalize_note(note: Option<String>) -> Result<Option<String>, AppError> {
    let Some(note) = note else {
        return Ok(None);
    };

    let note = note.trim();

    if note.is_empty() {
        return Ok(None);
    }

    if note.chars().count() > MAX_NOTE_CHARS {
        return Err(invalid(format!("摘录备注超过 {MAX_NOTE_CHARS} 个字符")));
    }

    Ok(Some(note.to_string()))
}

fn clamp_limit(limit: Option<u32>) -> i64 {
    match limit {
        Some(value) => i64::from(value).clamp(1, MAX_LIMIT),
        None => DEFAULT_LIMIT,
    }
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("EXCERPT_INVALID_INPUT", message)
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
             VALUES ('book-1', '观澜', '[]', 'txt', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");

        pool
    }

    fn input(content: &str, note: Option<&str>) -> CreateExcerptInput {
        CreateExcerptInput {
            book_id: "book-1".to_string(),
            locator_json: r#"{"type":"text","chapter":0,"offset":1,"length":4}"#.to_string(),
            content: content.to_string(),
            note: note.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn creates_lists_updates_and_deletes_excerpt() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);

        let excerpt = service
            .create(input("  一段摘录  ", Some(" 备注 ")))
            .await
            .expect("create");
        assert_eq!(excerpt.content, "一段摘录");
        assert_eq!(excerpt.note.as_deref(), Some("备注"));
        assert_eq!(excerpt.book_title.as_deref(), Some("观澜"));

        let list = service.list(Some("book-1"), Some(10)).await.expect("list");
        assert_eq!(list.len(), 1);

        let updated = service
            .update_note("book-1", &excerpt.id, Some("新备注".to_string()))
            .await
            .expect("update");
        assert_eq!(updated.note.as_deref(), Some("新备注"));

        service.delete("book-1", &excerpt.id).await.expect("delete");
        assert!(service
            .list(Some("book-1"), None)
            .await
            .expect("list")
            .is_empty());
    }

    #[tokio::test]
    async fn rejects_empty_content_and_bad_locator() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);

        let error = service.create(input("   ", None)).await.expect_err("empty");
        assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");

        let mut value = input("内容", None);
        value.locator_json = "not-json".to_string();
        let error = service.create(value).await.expect_err("locator");
        assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");
    }

    #[tokio::test]
    async fn rejects_missing_book_and_updates_missing_excerpt() {
        let pool = test_pool().await;
        let service = ExcerptService::new(&pool);

        let mut value = input("内容", None);
        value.book_id = "missing".to_string();
        let error = service.create(value).await.expect_err("missing book");
        assert_eq!(error.code(), "EXCERPT_BOOK_NOT_FOUND");

        let error = service
            .update_note("book-1", "missing", Some("备注".to_string()))
            .await
            .expect_err("missing excerpt");
        assert_eq!(error.code(), "EXCERPT_NOT_FOUND");
    }
}
