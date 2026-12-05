use sqlx::SqlitePool;

use crate::domain::book::Book;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct BookRow {
    id: String,
    title: String,
    subtitle: Option<String>,
    authors_json: String,
    publisher: Option<String>,
    published_at: Option<String>,
    language: Option<String>,
    description: Option<String>,
    cover_path: Option<String>,
    source_format: String,
    is_favorite: bool,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<BookRow> for Book {
    fn from(row: BookRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            subtitle: row.subtitle,
            authors_json: row.authors_json,
            publisher: row.publisher,
            published_at: row.published_at,
            language: row.language,
            description: row.description,
            cover_path: row.cover_path,
            source_format: row.source_format,
            is_favorite: row.is_favorite,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

pub struct BookRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, limit: i64) -> Result<Vec<Book>, AppError> {
        let rows: Vec<BookRow> = sqlx::query_as(
            "SELECT id, title, subtitle, authors_json, publisher, published_at, language,
                    description, cover_path, source_format, is_favorite, created_at, updated_at, deleted_at
             FROM books
             WHERE deleted_at IS NULL
             ORDER BY updated_at DESC
             LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(Book::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<Book>, AppError> {
        let row: Option<BookRow> = sqlx::query_as(
            "SELECT id, title, subtitle, authors_json, publisher, published_at, language,
                    description, cover_path, source_format, is_favorite, created_at, updated_at, deleted_at
             FROM books
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(Book::from))
    }

    /// M2 的导入编排会调用；当前仅由仓储测试覆盖。
    #[allow(dead_code)]
    pub async fn create(&self, book: &Book) -> Result<(), AppError> {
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
        .execute(self.pool)
        .await?;

        Ok(())
    }

    /// 更新可编辑元数据；`source_format` 与创建时间不允许修改。
    /// 返回 `false` 表示记录不存在或已软删除。
    pub async fn update(&self, book: &Book) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE books
             SET title = ?, subtitle = ?, authors_json = ?, publisher = ?, published_at = ?,
                 language = ?, description = ?, cover_path = ?, is_favorite = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(&book.title)
        .bind(&book.subtitle)
        .bind(&book.authors_json)
        .bind(&book.publisher)
        .bind(&book.published_at)
        .bind(&book.language)
        .bind(&book.description)
        .bind(&book.cover_path)
        .bind(book.is_favorite)
        .bind(&book.updated_at)
        .bind(&book.id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// 软删除书籍。文件清理由 M2 的导入/删除编排负责，不在仓储层处理。
    /// 返回 `false` 表示记录不存在或已软删除。
    pub async fn soft_delete(&self, id: &str, deleted_at: &str) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE books
             SET deleted_at = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn count(&self) -> Result<i64, AppError> {
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM books WHERE deleted_at IS NULL")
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
            .expect("memory database should open");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations should run");

        pool
    }

    fn sample_book(id: &str) -> Book {
        Book {
            id: id.to_string(),
            title: "观澜".to_string(),
            subtitle: None,
            authors_json: r#"["张三"]"#.to_string(),
            publisher: None,
            published_at: None,
            language: Some("zh".to_string()),
            description: None,
            cover_path: None,
            source_format: "epub".to_string(),
            is_favorite: false,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            deleted_at: None,
        }
    }

    #[tokio::test]
    async fn creates_and_reads_book() {
        let pool = test_pool().await;
        let repo = BookRepository::new(&pool);

        let book = sample_book("book-1");
        repo.create(&book).await.expect("book should be created");

        let loaded = repo.get("book-1").await.expect("query").expect("book");
        assert_eq!(loaded.title, "观澜");
        assert_eq!(loaded.authors_json, r#"["张三"]"#);
        assert!(!loaded.is_favorite);

        assert_eq!(repo.count().await.expect("count"), 1);
        assert_eq!(repo.list(10).await.expect("list").len(), 1);
    }

    #[tokio::test]
    async fn updates_book_metadata() {
        let pool = test_pool().await;
        let repo = BookRepository::new(&pool);
        repo.create(&sample_book("book-1"))
            .await
            .expect("book should be created");

        let mut book = repo.get("book-1").await.expect("query").expect("book");
        book.title = "新标题".to_string();
        book.authors_json = r#"["李四","王五"]"#.to_string();
        book.is_favorite = true;
        book.updated_at = "2026-02-01T00:00:00Z".to_string();

        assert!(repo.update(&book).await.expect("update"));

        let loaded = repo.get("book-1").await.expect("query").expect("book");
        assert_eq!(loaded.title, "新标题");
        assert_eq!(loaded.authors_json, r#"["李四","王五"]"#);
        assert!(loaded.is_favorite);
        assert_eq!(loaded.updated_at, "2026-02-01T00:00:00Z");
        assert_eq!(loaded.source_format, "epub");
    }

    #[tokio::test]
    async fn soft_delete_hides_book_from_reads() {
        let pool = test_pool().await;
        let repo = BookRepository::new(&pool);
        repo.create(&sample_book("book-1"))
            .await
            .expect("book should be created");

        assert!(repo
            .soft_delete("book-1", "2026-03-01T00:00:00Z")
            .await
            .expect("delete"));

        assert!(repo.get("book-1").await.expect("query").is_none());
        assert_eq!(repo.count().await.expect("count"), 0);
        assert!(repo.list(10).await.expect("list").is_empty());

        // 重复删除返回 false，避免重复写入。
        assert!(!repo
            .soft_delete("book-1", "2026-03-02T00:00:00Z")
            .await
            .expect("delete again"));
    }

    #[tokio::test]
    async fn update_missing_book_returns_false() {
        let pool = test_pool().await;
        let repo = BookRepository::new(&pool);

        assert!(!repo.update(&sample_book("missing")).await.expect("update"));
    }
}
