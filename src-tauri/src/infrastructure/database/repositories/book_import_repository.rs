use sqlx::SqlitePool;

use crate::domain::book::{Book, BookChapter, BookFile};
use crate::error::AppError;

/// 导入用例的持久化入口：书籍、文件与章节目录必须在同一事务内写入，
/// 避免出现有书籍无文件、或有书籍无目录的半成品状态。
pub struct BookImportRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookImportRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn insert_import(
        &self,
        book: &Book,
        file: &BookFile,
        chapters: &[BookChapter],
    ) -> Result<(), AppError> {
        let mut transaction = self.pool.begin().await?;

        sqlx::query(
            "INSERT INTO books
             (id, title, subtitle, authors_json, publisher, published_at, language,
              description, cover_path, source_format, is_favorite, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&book.id)
        .bind(&book.title)
        .bind(&book.subtitle)
        .bind(&book.authors_json)
        .bind(&book.publisher)
        .bind(&book.published_at)
        .bind(&book.language)
        .bind(&book.description)
        .bind(&book.cover_path)
        .bind(&book.source_format)
        .bind(book.is_favorite)
        .bind(&book.created_at)
        .bind(&book.updated_at)
        .bind(&book.deleted_at)
        .execute(&mut *transaction)
        .await?;

        sqlx::query(
            "INSERT INTO book_files
             (id, book_id, relative_path, original_filename, file_format,
              mime_type, file_size, file_hash, imported_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&file.id)
        .bind(&file.book_id)
        .bind(&file.relative_path)
        .bind(&file.original_filename)
        .bind(&file.file_format)
        .bind(&file.mime_type)
        .bind(file.file_size)
        .bind(&file.file_hash)
        .bind(&file.imported_at)
        .execute(&mut *transaction)
        .await?;

        for chapter in chapters {
            sqlx::query(
                "INSERT INTO book_chapters
                 (id, book_id, parent_id, title, href, order_index)
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&chapter.id)
            .bind(&chapter.book_id)
            .bind(&chapter.parent_id)
            .bind(&chapter.title)
            .bind(&chapter.href)
            .bind(chapter.order_index)
            .execute(&mut *transaction)
            .await?;
        }

        transaction.commit().await?;
        Ok(())
    }
}
