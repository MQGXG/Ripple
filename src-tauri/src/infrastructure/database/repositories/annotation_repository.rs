use sqlx::SqlitePool;

use crate::domain::annotation::Annotation;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct AnnotationRow {
    id: String,
    highlight_id: String,
    book_id: String,
    content: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<AnnotationRow> for Annotation {
    fn from(row: AnnotationRow) -> Self {
        Self {
            id: row.id,
            highlight_id: row.highlight_id,
            book_id: row.book_id,
            content: row.content,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

pub struct AnnotationRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> AnnotationRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, annotation: &Annotation) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO annotations
             (id, highlight_id, book_id, content, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&annotation.id)
        .bind(&annotation.highlight_id)
        .bind(&annotation.book_id)
        .bind(&annotation.content)
        .bind(&annotation.created_at)
        .bind(&annotation.updated_at)
        .bind(&annotation.deleted_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn list_by_book(&self, book_id: &str) -> Result<Vec<Annotation>, AppError> {
        let rows: Vec<AnnotationRow> = sqlx::query_as(
            "SELECT id, highlight_id, book_id, content, created_at, updated_at, deleted_at
             FROM annotations
             WHERE book_id = ? AND deleted_at IS NULL
             ORDER BY created_at ASC, id ASC",
        )
        .bind(book_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(Annotation::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<Annotation>, AppError> {
        let row: Option<AnnotationRow> = sqlx::query_as(
            "SELECT id, highlight_id, book_id, content, created_at, updated_at, deleted_at
             FROM annotations
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(Annotation::from))
    }

    pub async fn update_content(
        &self,
        book_id: &str,
        id: &str,
        content: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE annotations
             SET content = ?, updated_at = ?
             WHERE id = ? AND book_id = ? AND deleted_at IS NULL",
        )
        .bind(content)
        .bind(updated_at)
        .bind(id)
        .bind(book_id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn soft_delete(
        &self,
        book_id: &str,
        id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE annotations
             SET deleted_at = ?, updated_at = ?
             WHERE id = ? AND book_id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(id)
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

        sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES ('book-1', '观澜', '[]', 'epub', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");
        sqlx::query(
            "INSERT INTO highlights
             (id, book_id, locator_json, selected_text, color, created_at, updated_at)
             VALUES ('h1', 'book-1', '{}', '文字', 'yellow', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed highlight");

        pool
    }

    fn annotation(id: &str) -> Annotation {
        Annotation {
            id: id.to_string(),
            highlight_id: "h1".to_string(),
            book_id: "book-1".to_string(),
            content: "批注内容".to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            deleted_at: None,
        }
    }

    #[tokio::test]
    async fn creates_updates_and_lists_annotations() {
        let pool = test_pool().await;
        let repo = AnnotationRepository::new(&pool);
        repo.create(&annotation("a1")).await.expect("create");

        assert!(repo
            .update_content("book-1", "a1", "新批注", "2026-01-02T00:00:00Z")
            .await
            .expect("update"));

        let list = repo.list_by_book("book-1").await.expect("list");
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].content, "新批注");
    }

    #[tokio::test]
    async fn soft_delete_hides_annotation() {
        let pool = test_pool().await;
        let repo = AnnotationRepository::new(&pool);
        repo.create(&annotation("a1")).await.expect("create");

        assert!(repo
            .soft_delete("book-1", "a1", "2026-02-01T00:00:00Z")
            .await
            .expect("delete"));
        assert!(repo.list_by_book("book-1").await.expect("list").is_empty());
    }
}
