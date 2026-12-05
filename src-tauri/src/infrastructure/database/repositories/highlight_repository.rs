use sqlx::SqlitePool;

use crate::domain::highlight::Highlight;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct HighlightRow {
    id: String,
    book_id: String,
    locator_json: String,
    selected_text: String,
    color: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<HighlightRow> for Highlight {
    fn from(row: HighlightRow) -> Self {
        Self {
            id: row.id,
            book_id: row.book_id,
            locator_json: row.locator_json,
            selected_text: row.selected_text,
            color: row.color,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

pub struct HighlightRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> HighlightRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, highlight: &Highlight) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO highlights
             (id, book_id, locator_json, selected_text, color, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&highlight.id)
        .bind(&highlight.book_id)
        .bind(&highlight.locator_json)
        .bind(&highlight.selected_text)
        .bind(&highlight.color)
        .bind(&highlight.created_at)
        .bind(&highlight.updated_at)
        .bind(&highlight.deleted_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn list_by_book(&self, book_id: &str) -> Result<Vec<Highlight>, AppError> {
        let rows: Vec<HighlightRow> = sqlx::query_as(
            "SELECT id, book_id, locator_json, selected_text, color,
                    created_at, updated_at, deleted_at
             FROM highlights
             WHERE book_id = ? AND deleted_at IS NULL
             ORDER BY created_at ASC, id ASC",
        )
        .bind(book_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(Highlight::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<Highlight>, AppError> {
        let row: Option<HighlightRow> = sqlx::query_as(
            "SELECT id, book_id, locator_json, selected_text, color,
                    created_at, updated_at, deleted_at
             FROM highlights
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(Highlight::from))
    }

    /// 更新颜色；返回 `false` 表示高亮不存在或已删除。
    pub async fn update_color(
        &self,
        book_id: &str,
        id: &str,
        color: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE highlights
             SET color = ?, updated_at = ?
             WHERE id = ? AND book_id = ? AND deleted_at IS NULL",
        )
        .bind(color)
        .bind(updated_at)
        .bind(id)
        .bind(book_id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// 软删除高亮，并同时软删除它下面的批注。
    pub async fn soft_delete_with_annotations(
        &self,
        book_id: &str,
        id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let mut transaction = self.pool.begin().await?;

        let result = sqlx::query(
            "UPDATE highlights
             SET deleted_at = ?, updated_at = ?
             WHERE id = ? AND book_id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(id)
        .bind(book_id)
        .execute(&mut *transaction)
        .await?;

        if result.rows_affected() == 0 {
            transaction.rollback().await?;
            return Ok(false);
        }

        sqlx::query(
            "UPDATE annotations
             SET deleted_at = ?, updated_at = ?
             WHERE highlight_id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(id)
        .execute(&mut *transaction)
        .await?;

        transaction.commit().await?;
        Ok(true)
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

    fn highlight(id: &str) -> Highlight {
        Highlight {
            id: id.to_string(),
            book_id: "book-1".to_string(),
            locator_json: r#"{"type":"epub","cfi":"epubcfi(/6/2)"}"#.to_string(),
            selected_text: "一段文字".to_string(),
            color: Some("yellow".to_string()),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            deleted_at: None,
        }
    }

    #[tokio::test]
    async fn creates_lists_and_updates_color() {
        let pool = test_pool().await;
        let repo = HighlightRepository::new(&pool);
        repo.create(&highlight("h1")).await.expect("create");

        let list = repo.list_by_book("book-1").await.expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].color.as_deref(), Some("yellow"));

        assert!(repo
            .update_color("book-1", "h1", "green", "2026-01-02T00:00:00Z")
            .await
            .expect("update"));
        assert_eq!(
            repo.get("h1")
                .await
                .expect("get")
                .expect("h")
                .color
                .as_deref(),
            Some("green")
        );
    }

    #[tokio::test]
    async fn deleting_highlight_cascades_annotations() {
        let pool = test_pool().await;
        let repo = HighlightRepository::new(&pool);
        repo.create(&highlight("h1")).await.expect("create");

        sqlx::query(
            "INSERT INTO annotations
             (id, highlight_id, book_id, content, created_at, updated_at)
             VALUES ('a1', 'h1', 'book-1', '批注', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed annotation");

        assert!(repo
            .soft_delete_with_annotations("book-1", "h1", "2026-02-01T00:00:00Z")
            .await
            .expect("delete"));
        assert!(repo.list_by_book("book-1").await.expect("list").is_empty());

        let count: (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM annotations WHERE deleted_at IS NULL")
                .fetch_one(&pool)
                .await
                .expect("count");
        assert_eq!(count.0, 0);
    }
}
