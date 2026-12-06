use sqlx::SqlitePool;

use crate::domain::book::{BookGroup, BookGroupSummary};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct BookGroupRow {
    id: String,
    name: String,
    sort_order: i64,
    created_at: String,
    updated_at: String,
    book_count: i64,
}

impl From<BookGroupRow> for BookGroupSummary {
    fn from(row: BookGroupRow) -> Self {
        Self {
            group: BookGroup {
                id: row.id,
                name: row.name,
                sort_order: row.sort_order,
                created_at: row.created_at,
                updated_at: row.updated_at,
            },
            book_count: row.book_count,
        }
    }
}

pub struct BookGroupRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookGroupRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self) -> Result<Vec<BookGroupSummary>, AppError> {
        let rows: Vec<BookGroupRow> = sqlx::query_as(
            "SELECT g.id, g.name, g.sort_order, g.created_at, g.updated_at,
                    (SELECT COUNT(*) FROM books b
                     WHERE b.group_id = g.id AND b.deleted_at IS NULL) AS book_count
             FROM book_groups g
             ORDER BY g.sort_order ASC, g.created_at ASC",
        )
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(BookGroupSummary::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<BookGroup>, AppError> {
        let row: Option<(String, String, i64, String, String)> = sqlx::query_as(
            "SELECT id, name, sort_order, created_at, updated_at
             FROM book_groups WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(
            row.map(|(id, name, sort_order, created_at, updated_at)| BookGroup {
                id,
                name,
                sort_order,
                created_at,
                updated_at,
            }),
        )
    }

    pub async fn name_exists(
        &self,
        name: &str,
        exclude_id: Option<&str>,
    ) -> Result<bool, AppError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM book_groups
             WHERE name = ? AND (? IS NULL OR id <> ?)",
        )
        .bind(name)
        .bind(exclude_id)
        .bind(exclude_id)
        .fetch_one(self.pool)
        .await?;

        Ok(count > 0)
    }

    pub async fn create(&self, group: &BookGroup) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO book_groups (id, name, sort_order, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&group.id)
        .bind(&group.name)
        .bind(group.sort_order)
        .bind(&group.created_at)
        .bind(&group.updated_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn rename(&self, id: &str, name: &str, updated_at: &str) -> Result<bool, AppError> {
        let result = sqlx::query("UPDATE book_groups SET name = ?, updated_at = ? WHERE id = ?")
            .bind(name)
            .bind(updated_at)
            .bind(id)
            .execute(self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn delete(&self, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM book_groups WHERE id = ?")
            .bind(id)
            .execute(self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn next_sort_order(&self) -> Result<i64, AppError> {
        let (next,): (i64,) =
            sqlx::query_as("SELECT COALESCE(MAX(sort_order), -1) + 1 FROM book_groups")
                .fetch_one(self.pool)
                .await?;

        Ok(next)
    }

    pub async fn ungrouped_count(&self) -> Result<i64, AppError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM books WHERE group_id IS NULL AND deleted_at IS NULL",
        )
        .fetch_one(self.pool)
        .await?;

        Ok(count)
    }
}
