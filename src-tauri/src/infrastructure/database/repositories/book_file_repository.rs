use sqlx::SqlitePool;

use crate::domain::book::BookFile;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
#[allow(dead_code)]
struct BookFileRow {
    id: String,
    book_id: String,
    relative_path: String,
    original_filename: String,
    file_format: String,
    mime_type: Option<String>,
    file_size: i64,
    file_hash: String,
    imported_at: String,
}

impl From<BookFileRow> for BookFile {
    fn from(row: BookFileRow) -> Self {
        Self {
            id: row.id,
            book_id: row.book_id,
            relative_path: row.relative_path,
            original_filename: row.original_filename,
            file_format: row.file_format,
            mime_type: row.mime_type,
            file_size: row.file_size,
            file_hash: row.file_hash,
            imported_at: row.imported_at,
        }
    }
}

/// M2 的导入去重与文件列表会接入；当前仅由仓储测试覆盖。
#[allow(dead_code)]
pub struct BookFileRepository<'a> {
    pool: &'a SqlitePool,
}

#[allow(dead_code)]
impl<'a> BookFileRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_by_book(&self, book_id: &str) -> Result<Vec<BookFile>, AppError> {
        let rows: Vec<BookFileRow> = sqlx::query_as(
            "SELECT id, book_id, relative_path, original_filename, file_format,
                    mime_type, file_size, file_hash, imported_at
             FROM book_files
             WHERE book_id = ?
             ORDER BY imported_at ASC, id ASC",
        )
        .bind(book_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(BookFile::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<BookFile>, AppError> {
        let row: Option<BookFileRow> = sqlx::query_as(
            "SELECT id, book_id, relative_path, original_filename, file_format,
                    mime_type, file_size, file_hash, imported_at
             FROM book_files
             WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(BookFile::from))
    }

    /// 同一本书内按内容哈希查找，用于重复导入同一文件时复用记录。
    pub async fn find_by_hash(
        &self,
        book_id: &str,
        file_hash: &str,
    ) -> Result<Option<BookFile>, AppError> {
        let row: Option<BookFileRow> = sqlx::query_as(
            "SELECT id, book_id, relative_path, original_filename, file_format,
                    mime_type, file_size, file_hash, imported_at
             FROM book_files
             WHERE book_id = ? AND file_hash = ?",
        )
        .bind(book_id)
        .bind(file_hash)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(BookFile::from))
    }

    /// 跨书籍按内容哈希查找，用于导入去重与「同一文件多个书库入口」判断。
    pub async fn find_any_by_hash(&self, file_hash: &str) -> Result<Option<BookFile>, AppError> {
        let row: Option<BookFileRow> = sqlx::query_as(
            "SELECT id, book_id, relative_path, original_filename, file_format,
                    mime_type, file_size, file_hash, imported_at
             FROM book_files
             WHERE file_hash = ?
             ORDER BY imported_at ASC
             LIMIT 1",
        )
        .bind(file_hash)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(BookFile::from))
    }

    /// M2 的导入编排会调用；当前仅由仓储测试覆盖。
    pub async fn create(&self, file: &BookFile) -> Result<(), AppError> {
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
        .execute(self.pool)
        .await?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::book::Book;
    use crate::infrastructure::database::repositories::book_repository::BookRepository;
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

    async fn seed_book(pool: &SqlitePool, id: &str) {
        BookRepository::new(pool)
            .create(&Book {
                id: id.to_string(),
                title: "观澜".to_string(),
                subtitle: None,
                authors_json: "[]".to_string(),
                publisher: None,
                published_at: None,
                language: None,
                description: None,
                cover_path: None,
                source_format: "epub".to_string(),
                is_favorite: false,
                group_id: None,
                created_at: "2026-01-01T00:00:00Z".to_string(),
                updated_at: "2026-01-01T00:00:00Z".to_string(),
                deleted_at: None,
            })
            .await
            .expect("seed book");
    }

    fn sample_file(id: &str, book_id: &str, hash: &str) -> BookFile {
        BookFile {
            id: id.to_string(),
            book_id: book_id.to_string(),
            relative_path: format!("books/{id}.epub"),
            original_filename: "sample.epub".to_string(),
            file_format: "epub".to_string(),
            mime_type: Some("application/epub+zip".to_string()),
            file_size: 1024,
            file_hash: hash.to_string(),
            imported_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn creates_and_lists_files_by_book() {
        let pool = test_pool().await;
        seed_book(&pool, "book-1").await;
        seed_book(&pool, "book-2").await;

        let repo = BookFileRepository::new(&pool);
        repo.create(&sample_file("file-1", "book-1", "hash-a"))
            .await
            .expect("create file");
        repo.create(&sample_file("file-2", "book-2", "hash-b"))
            .await
            .expect("create file");

        let files = repo.list_by_book("book-1").await.expect("list");
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].id, "file-1");
        assert_eq!(files[0].mime_type.as_deref(), Some("application/epub+zip"));
    }

    #[tokio::test]
    async fn finds_files_by_hash_per_book_and_globally() {
        let pool = test_pool().await;
        seed_book(&pool, "book-1").await;

        let repo = BookFileRepository::new(&pool);
        repo.create(&sample_file("file-1", "book-1", "hash-a"))
            .await
            .expect("create file");

        assert_eq!(
            repo.find_by_hash("book-1", "hash-a")
                .await
                .expect("query")
                .expect("file")
                .id,
            "file-1"
        );
        assert!(repo
            .find_by_hash("book-1", "missing")
            .await
            .expect("query")
            .is_none());
        assert_eq!(
            repo.find_any_by_hash("hash-a")
                .await
                .expect("query")
                .expect("file")
                .id,
            "file-1"
        );
    }
}
