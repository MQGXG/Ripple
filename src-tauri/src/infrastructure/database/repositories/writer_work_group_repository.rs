use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::writer_work::WriterWorkGroup;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct WriterWorkGroupRow {
    id: String,
    name: String,
    sort_order: i64,
    hidden_at: Option<String>,
    created_at: String,
    updated_at: String,
}

impl From<WriterWorkGroupRow> for WriterWorkGroup {
    fn from(row: WriterWorkGroupRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            sort_order: row.sort_order,
            hidden_at: row.hidden_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT id, name, order_index AS sort_order, hidden_at,
        created_at, updated_at
 FROM writer_work_groups";

pub struct WriterWorkGroupRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WriterWorkGroupRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, include_hidden: bool) -> Result<Vec<WriterWorkGroup>, AppError> {
        let sql = if include_hidden {
            format!("{SELECT_COLUMNS} ORDER BY order_index, created_at, id")
        } else {
            format!("{SELECT_COLUMNS} WHERE hidden_at IS NULL ORDER BY order_index, created_at, id")
        };

        let rows: Vec<WriterWorkGroupRow> = sqlx::query_as(&sql).fetch_all(self.pool).await?;
        Ok(rows.into_iter().map(WriterWorkGroup::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<WriterWorkGroup>, AppError> {
        let row: Option<WriterWorkGroupRow> =
            sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE id = ?"))
                .bind(id)
                .fetch_optional(self.pool)
                .await?;

        Ok(row.map(WriterWorkGroup::from))
    }

    pub async fn next_sort_order(&self) -> Result<i64, AppError> {
        let (next,): (i64,) = sqlx::query_as(
            "SELECT COALESCE(MAX(order_index), -1) + 1 FROM (
                 SELECT order_index FROM writer_works
                 UNION ALL
                 SELECT order_index FROM writer_work_groups
             )",
        )
        .fetch_one(self.pool)
        .await?;

        Ok(next)
    }

    pub async fn name_exists(
        &self,
        name: &str,
        exclude_id: Option<&str>,
    ) -> Result<bool, AppError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM writer_work_groups
             WHERE LOWER(name) = LOWER(?)
               AND (? IS NULL OR id <> ?)",
        )
        .bind(name)
        .bind(exclude_id)
        .bind(exclude_id)
        .fetch_one(self.pool)
        .await?;

        Ok(count > 0)
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        group: &WriterWorkGroup,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO writer_work_groups
             (id, name, order_index, hidden_at, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&group.id)
        .bind(&group.name)
        .bind(group.sort_order)
        .bind(&group.hidden_at)
        .bind(&group.created_at)
        .bind(&group.updated_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn rename_in(
        conn: &mut SqliteConnection,
        id: &str,
        name: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result =
            sqlx::query("UPDATE writer_work_groups SET name = ?, updated_at = ? WHERE id = ?")
                .bind(name)
                .bind(updated_at)
                .bind(id)
                .execute(&mut *conn)
                .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn set_hidden_in(
        conn: &mut SqliteConnection,
        id: &str,
        hidden_at: Option<&str>,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result =
            sqlx::query("UPDATE writer_work_groups SET hidden_at = ?, updated_at = ? WHERE id = ?")
                .bind(hidden_at)
                .bind(updated_at)
                .bind(id)
                .execute(&mut *conn)
                .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn clear_works_in(
        conn: &mut SqliteConnection,
        group_id: &str,
        updated_at: &str,
    ) -> Result<(), AppError> {
        sqlx::query("UPDATE writer_works SET group_id = NULL, updated_at = ? WHERE group_id = ?")
            .bind(updated_at)
            .bind(group_id)
            .execute(&mut *conn)
            .await?;

        Ok(())
    }

    pub async fn delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM writer_work_groups WHERE id = ?")
            .bind(id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn set_order_in(
        conn: &mut SqliteConnection,
        id: &str,
        order_index: i64,
    ) -> Result<bool, AppError> {
        let result = sqlx::query("UPDATE writer_work_groups SET order_index = ? WHERE id = ?")
            .bind(order_index)
            .bind(id)
            .execute(&mut *conn)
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

        pool
    }

    fn group(id: &str, name: &str) -> WriterWorkGroup {
        WriterWorkGroup {
            id: id.to_string(),
            name: name.to_string(),
            sort_order: 0,
            hidden_at: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn creates_lists_renames_hides_and_deletes_groups() {
        let pool = test_pool().await;
        let repo = WriterWorkGroupRepository::new(&pool);
        let mut tx = pool.begin().await.expect("tx");
        WriterWorkGroupRepository::create_in(&mut tx, &group("group-1", "Long"))
            .await
            .expect("group 1");
        WriterWorkGroupRepository::create_in(&mut tx, &group("group-2", "短篇"))
            .await
            .expect("group 2");
        tx.commit().await.expect("commit");

        assert_eq!(repo.list(false).await.expect("list").len(), 2);
        assert!(repo.name_exists("Long", None).await.expect("exists"));
        assert!(repo
            .name_exists("long", None)
            .await
            .expect("case insensitive"));

        let mut tx = pool.begin().await.expect("tx");
        assert!(WriterWorkGroupRepository::rename_in(
            &mut tx,
            "group-1",
            "新名字",
            "2026-02-01T00:00:00Z"
        )
        .await
        .expect("rename"));
        tx.commit().await.expect("commit");

        let mut tx = pool.begin().await.expect("tx");
        assert!(WriterWorkGroupRepository::set_hidden_in(
            &mut tx,
            "group-1",
            Some("2026-03-01T00:00:00Z"),
            "2026-03-01T00:00:00Z"
        )
        .await
        .expect("hide"));
        tx.commit().await.expect("commit");
        assert_eq!(repo.list(false).await.expect("visible").len(), 1);
        assert_eq!(repo.list(true).await.expect("all").len(), 2);

        let mut tx = pool.begin().await.expect("tx");
        assert!(WriterWorkGroupRepository::delete_in(&mut tx, "group-2")
            .await
            .expect("delete"));
        tx.commit().await.expect("commit");
        assert!(repo.get("group-2").await.expect("get").is_none());
    }
}
