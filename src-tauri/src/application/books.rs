use chrono::Utc;
use sqlx::SqlitePool;

use crate::domain::book::{Book, BookChapter, BookFile};
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_chapter_repository::BookChapterRepository;
use crate::infrastructure::database::repositories::book_file_repository::BookFileRepository;
use crate::infrastructure::database::repositories::book_repository::BookRepository;

/// 书籍元数据更新入参。由 command 层校验并转换后传入，避免 DTO 进入 application。
pub struct BookMetadataUpdate {
    pub id: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub authors: Vec<String>,
    pub publisher: Option<String>,
    pub published_at: Option<String>,
    pub language: Option<String>,
    pub description: Option<String>,
    pub cover_path: Option<String>,
    pub is_favorite: bool,
}

pub struct BookService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, limit: i64) -> Result<Vec<Book>, AppError> {
        BookRepository::new(self.pool).list(limit).await
    }

    pub async fn count(&self) -> Result<i64, AppError> {
        BookRepository::new(self.pool).count().await
    }

    pub async fn get(&self, id: &str) -> Result<Book, AppError> {
        BookRepository::new(self.pool)
            .get(id)
            .await?
            .ok_or_else(book_not_found)
    }

    pub async fn list_files(&self, book_id: &str) -> Result<Vec<BookFile>, AppError> {
        BookRepository::new(self.pool)
            .get(book_id)
            .await?
            .ok_or_else(book_not_found)?;

        BookFileRepository::new(self.pool)
            .list_by_book(book_id)
            .await
    }

    pub async fn list_chapters(&self, book_id: &str) -> Result<Vec<BookChapter>, AppError> {
        // 先确认书籍存在且未软删除，避免为已删除书籍读取目录。
        BookRepository::new(self.pool)
            .get(book_id)
            .await?
            .ok_or_else(book_not_found)?;

        BookChapterRepository::new(self.pool)
            .list_by_book(book_id)
            .await
    }

    pub async fn update_metadata(&self, update: BookMetadataUpdate) -> Result<Book, AppError> {
        let repository = BookRepository::new(self.pool);
        let mut book = repository
            .get(&update.id)
            .await?
            .ok_or_else(book_not_found)?;

        book.title = update.title;
        book.subtitle = update.subtitle;
        book.authors_json = serde_json::to_string(&update.authors)?;
        book.publisher = update.publisher;
        book.published_at = update.published_at;
        book.language = update.language;
        book.description = update.description;
        book.cover_path = update.cover_path;
        book.is_favorite = update.is_favorite;
        book.updated_at = Utc::now().to_rfc3339();

        if !repository.update(&book).await? {
            return Err(book_not_found());
        }

        Ok(book)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let deleted_at = Utc::now().to_rfc3339();

        if !BookRepository::new(self.pool)
            .soft_delete(id, &deleted_at)
            .await?
        {
            return Err(book_not_found());
        }

        Ok(())
    }
}

fn book_not_found() -> AppError {
    AppError::business("BOOK_NOT_FOUND", "书籍不存在或已删除")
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
            .expect("memory database should open");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations should run");

        pool
    }

    fn seed_book(id: &str) -> Book {
        Book {
            id: id.to_string(),
            title: "旧标题".to_string(),
            subtitle: None,
            authors_json: "[]".to_string(),
            publisher: None,
            published_at: None,
            language: None,
            description: None,
            cover_path: None,
            source_format: "epub".to_string(),
            is_favorite: false,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            deleted_at: None,
        }
    }

    fn update_input(id: &str) -> BookMetadataUpdate {
        BookMetadataUpdate {
            id: id.to_string(),
            title: "新标题".to_string(),
            subtitle: Some("副标题".to_string()),
            authors: vec!["张三".to_string(), "李四".to_string()],
            publisher: Some("出版社".to_string()),
            published_at: Some("2020".to_string()),
            language: Some("zh".to_string()),
            description: Some("简介".to_string()),
            cover_path: Some("covers/book-1.png".to_string()),
            is_favorite: true,
        }
    }

    #[tokio::test]
    async fn updates_metadata_and_serializes_authors() {
        let pool = test_pool().await;
        BookRepository::new(&pool)
            .create(&seed_book("book-1"))
            .await
            .expect("seed book");

        let service = BookService::new(&pool);
        let book = service
            .update_metadata(update_input("book-1"))
            .await
            .expect("update");

        assert_eq!(book.title, "新标题");
        assert_eq!(book.authors_json, r#"["张三","李四"]"#);
        assert!(book.is_favorite);
        assert_ne!(book.updated_at, "2026-01-01T00:00:00Z");
    }

    #[tokio::test]
    async fn updating_missing_book_reports_not_found() {
        let pool = test_pool().await;
        let service = BookService::new(&pool);

        let error = service
            .update_metadata(update_input("missing"))
            .await
            .expect_err("missing book should fail");

        assert!(matches!(
            error,
            AppError::Business {
                code: "BOOK_NOT_FOUND",
                ..
            }
        ));
    }

    #[tokio::test]
    async fn deleting_missing_book_reports_not_found() {
        let pool = test_pool().await;
        let service = BookService::new(&pool);

        let error = service.delete("missing").await.expect_err("should fail");
        assert!(matches!(
            error,
            AppError::Business {
                code: "BOOK_NOT_FOUND",
                ..
            }
        ));
    }

    #[tokio::test]
    async fn deleted_book_is_no_longer_readable() {
        let pool = test_pool().await;
        BookRepository::new(&pool)
            .create(&seed_book("book-1"))
            .await
            .expect("seed book");

        let service = BookService::new(&pool);
        service.delete("book-1").await.expect("delete");

        let error = service.get("book-1").await.expect_err("should be gone");
        assert!(matches!(
            error,
            AppError::Business {
                code: "BOOK_NOT_FOUND",
                ..
            }
        ));
    }

    #[tokio::test]
    async fn lists_empty_chapters_for_existing_book() {
        let pool = test_pool().await;
        BookRepository::new(&pool)
            .create(&seed_book("book-1"))
            .await
            .expect("seed book");

        let service = BookService::new(&pool);
        let chapters = service.list_chapters("book-1").await.expect("chapters");
        assert!(chapters.is_empty());
    }

    #[tokio::test]
    async fn listing_chapters_for_missing_book_reports_not_found() {
        let pool = test_pool().await;
        let service = BookService::new(&pool);

        let error = service
            .list_chapters("missing")
            .await
            .expect_err("missing book should fail");
        assert!(matches!(
            error,
            AppError::Business {
                code: "BOOK_NOT_FOUND",
                ..
            }
        ));
    }
}
