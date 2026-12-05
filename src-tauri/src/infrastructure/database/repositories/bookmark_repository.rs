use sqlx::SqlitePool;

use crate::domain::bookmark::Bookmark;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct BookmarkRow {
    id: String,
    book_id: String,
    locator_json: String,
    label: Option<String>,
    created_at: String,
    deleted_at: Option<String>,
}

impl From<BookmarkRow> for Bookmark {
    fn from(row: BookmarkRow) -> Self {
        Self {
            id: row.id,
            book_id: row.book_id,
            locator_json: row.locator_json,
            label: row.label,
            created_at: row.created_at,
            deleted_at: row.deleted_at,
        }
    }
}

pub struct BookmarkRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookmarkRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, bookmark: &Bookmark) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO bookmarks (id, book_id, locator_json, label, created_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&bookmark.id)
        .bind(&bookmark.book_id)
        .bind(&bookmark.locator_json)
        .bind(&bookmark.label)
        .bind(&bookmark.created_at)
        .bind(&bookmark.deleted_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn list_by_book(&self, book_id: &str) -> Result<Vec<Bookmark>, AppError> {
        let rows: Vec<BookmarkRow> = sqlx::query_as(
            "SELECT id, book_id, locator_json, label, created_at, deleted_at
             FROM bookmarks
             WHERE book_id = ? AND deleted_at IS NULL
             ORDER BY created_at DESC, id DESC",
        )
        .bind(book_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(Bookmark::from).collect())
    }

    /// 软删除；返回 `false` 表示书签不存在、已删除或不属于该书。
    pub async fn soft_delete(
        &self,
        book_id: &str,
        bookmark_id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE bookmarks
             SET deleted_at = ?
             WHERE id = ? AND book_id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(bookmark_id)
        .bind(book_id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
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

        for id in ["book-1", "book-2"] {
            sqlx::query(
                "INSERT INTO books
                 (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
                 VALUES (?, '观澜', '[]', 'epub', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .execute(&pool)
            .await
            .expect("seed book");
        }

        pool
    }

    fn bookmark(id: &str, book_id: &str, created_at: &str) -> Bookmark {
        Bookmark {
            id: id.to_string(),
            book_id: book_id.to_string(),
            locator_json: r#"{"type":"epub","cfi":"x"}"#.to_string(),
            label: Some("第一章".to_string()),
            created_at: created_at.to_string(),
            deleted_at: None,
        }
    }

    #[tokio::test]
    async fn creates_and_lists_bookmarks_newest_first() {
        let pool = test_pool().await;
        let repo = BookmarkRepository::new(&pool);

        repo.create(&bookmark("b1", "book-1", "2026-01-01T00:00:00Z"))
            .await
            .expect("create");
        repo.create(&bookmark("b2", "book-1", "2026-01-02T00:00:00Z"))
            .await
            .expect("create");
        repo.create(&bookmark("b3", "book-2", "2026-01-03T00:00:00Z"))
            .await
            .expect("create");

        let list = repo.list_by_book("book-1").await.expect("list");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].id, "b2");
        assert_eq!(list[1].id, "b1");
    }

    #[tokio::test]
    async fn soft_delete_only_removes_matching_book() {
        let pool = test_pool().await;
        let repo = BookmarkRepository::new(&pool);
        repo.create(&bookmark("b1", "book-1", "2026-01-01T00:00:00Z"))
            .await
            .expect("create");

        assert!(!repo
            .soft_delete("book-2", "b1", "2026-02-01T00:00:00Z")
            .await
            .expect("wrong book"));
        assert!(repo
            .soft_delete("book-1", "b1", "2026-02-01T00:00:00Z")
            .await
            .expect("delete"));
        assert!(repo.list_by_book("book-1").await.expect("list").is_empty());
    }
}
