use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::reader_note::ReaderNote;
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::database::repositories::reader_note_repository::ReaderNoteRepository;

const MAX_ID_CHARS: usize = 64;
const MAX_LOCATOR_CHARS: usize = 8_192;
const MAX_QUOTE_CHARS: usize = 2_000;
const MAX_CONTENT_CHARS: usize = 10_000;

pub struct CreateReaderNoteInput {
    pub book_id: String,
    pub locator_json: String,
    pub quote: String,
    pub content: String,
}

pub struct ReaderNoteService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ReaderNoteService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, book_id: String) -> Result<Vec<ReaderNote>, AppError> {
        let book_id = book_id.trim();
        ensure_id(book_id, "书籍 ID")?;
        ensure_book_exists(self.pool, book_id).await?;
        ReaderNoteRepository::new(self.pool)
            .list_by_book(book_id)
            .await
    }

    pub async fn create(&self, input: CreateReaderNoteInput) -> Result<ReaderNote, AppError> {
        let book_id = input.book_id.trim();
        ensure_id(book_id, "书籍 ID")?;
        ensure_book_exists(self.pool, book_id).await?;

        let locator = input.locator_json.trim();
        if locator.is_empty() || locator.chars().count() > MAX_LOCATOR_CHARS {
            return Err(invalid("笔记定位为空或过长"));
        }
        serde_json::from_str::<serde_json::Value>(locator)
            .map_err(|_| invalid("笔记定位不是合法 JSON"))?;

        let quote = input.quote.trim();
        if quote.is_empty() || quote.chars().count() > MAX_QUOTE_CHARS {
            return Err(invalid("笔记引用文字为空或过长"));
        }

        let content = input.content.trim();
        if content.is_empty() || content.chars().count() > MAX_CONTENT_CHARS {
            return Err(invalid("笔记内容为空或过长"));
        }

        let now = Utc::now().to_rfc3339();
        let note = ReaderNote {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.to_string(),
            locator_json: locator.to_string(),
            quote: quote.to_string(),
            content: content.to_string(),
            created_at: now.clone(),
            updated_at: now,
            deleted_at: None,
        };

        ReaderNoteRepository::new(self.pool).create(&note).await?;

        Ok(note)
    }

    pub async fn update(&self, id: &str, content: String) -> Result<ReaderNote, AppError> {
        let id = id.trim();
        ensure_id(id, "笔记 ID")?;
        let content = content.trim();
        if content.is_empty() || content.chars().count() > MAX_CONTENT_CHARS {
            return Err(invalid("笔记内容为空或过长"));
        }

        let repository = ReaderNoteRepository::new(self.pool);
        let updated = repository
            .update_content(id, content, &Utc::now().to_rfc3339())
            .await?;

        if !updated {
            return Err(not_found());
        }

        repository.get(id).await?.ok_or_else(not_found)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = id.trim();
        ensure_id(id, "笔记 ID")?;

        if !ReaderNoteRepository::new(self.pool)
            .soft_delete(id, &Utc::now().to_rfc3339())
            .await?
        {
            return Err(not_found());
        }

        Ok(())
    }
}

async fn ensure_book_exists(pool: &SqlitePool, book_id: &str) -> Result<(), AppError> {
    if BookRepository::new(pool).get(book_id).await?.is_none() {
        return Err(AppError::business(
            "READER_NOTE_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
    }

    Ok(())
}

fn ensure_id(id: &str, field: &str) -> Result<(), AppError> {
    if id.is_empty() {
        return Err(invalid(format!("{field} 不能为空")));
    }
    if id.chars().count() > MAX_ID_CHARS {
        return Err(invalid(format!("{field} 过长")));
    }
    Ok(())
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("READER_NOTE_INVALID_INPUT", message)
}

fn not_found() -> AppError {
    AppError::business("READER_NOTE_NOT_FOUND", "阅读笔记不存在或已删除")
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

    fn input(content: &str) -> CreateReaderNoteInput {
        CreateReaderNoteInput {
            book_id: "book-1".to_string(),
            locator_json: r#"{"type":"text","chapter":0,"offset":1,"length":4}"#.to_string(),
            quote: "一段原文".to_string(),
            content: content.to_string(),
        }
    }

    #[tokio::test]
    async fn creates_lists_updates_and_deletes_notes() {
        let pool = test_pool().await;
        let service = ReaderNoteService::new(&pool);

        let note = service.create(input("我的想法")).await.expect("create");
        assert_eq!(note.content, "我的想法");
        assert_eq!(note.quote, "一段原文");

        let list = service.list("book-1".to_string()).await.expect("list");
        assert_eq!(list.len(), 1);

        let updated = service
            .update(&note.id, "修改后的想法".to_string())
            .await
            .expect("update");
        assert_eq!(updated.content, "修改后的想法");

        service.delete(&note.id).await.expect("delete");
        assert!(service
            .list("book-1".to_string())
            .await
            .expect("list")
            .is_empty());
    }

    #[tokio::test]
    async fn rejects_invalid_notes() {
        let pool = test_pool().await;
        let service = ReaderNoteService::new(&pool);

        let mut bad_locator = input("内容");
        bad_locator.locator_json = "{".to_string();
        let error = service.create(bad_locator).await.expect_err("locator");
        assert_eq!(error.code(), "READER_NOTE_INVALID_INPUT");

        let mut empty_content = input(" ");
        empty_content.content = " ".to_string();
        let error = service.create(empty_content).await.expect_err("content");
        assert_eq!(error.code(), "READER_NOTE_INVALID_INPUT");

        let mut missing_book = input("内容");
        missing_book.book_id = "missing".to_string();
        let error = service.create(missing_book).await.expect_err("book");
        assert_eq!(error.code(), "READER_NOTE_BOOK_NOT_FOUND");
    }
}
