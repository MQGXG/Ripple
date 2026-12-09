use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::character::CharacterGroup;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct CharacterGroupRow {
    id: String,
    work_id: String,
    name: String,
    sort_order: i64,
    created_at: String,
    updated_at: String,
}

impl From<CharacterGroupRow> for CharacterGroup {
    fn from(row: CharacterGroupRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            name: row.name,
            sort_order: row.sort_order,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT id, work_id, name, sort_order, created_at, updated_at
 FROM writer_character_groups";

pub struct CharacterGroupRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> CharacterGroupRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, work_id: &str) -> Result<Vec<CharacterGroup>, AppError> {
        let rows: Vec<CharacterGroupRow> = sqlx::query_as(&format!(
            "{SELECT_COLUMNS} WHERE work_id = ? ORDER BY sort_order ASC, created_at ASC"
        ))
        .bind(work_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(CharacterGroup::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<CharacterGroup>, AppError> {
        let row: Option<CharacterGroupRow> =
            sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE id = ?"))
                .bind(id)
                .fetch_optional(self.pool)
                .await?;

        Ok(row.map(CharacterGroup::from))
    }

    pub async fn name_exists(
        &self,
        work_id: &str,
        name: &str,
        exclude_id: Option<&str>,
    ) -> Result<bool, AppError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM writer_character_groups
             WHERE work_id = ? AND LOWER(name) = LOWER(?)
               AND (? IS NULL OR id <> ?)",
        )
        .bind(work_id)
        .bind(name)
        .bind(exclude_id)
        .bind(exclude_id)
        .fetch_one(self.pool)
        .await?;

        Ok(count > 0)
    }

    pub async fn next_sort_order_in(
        conn: &mut SqliteConnection,
        work_id: &str,
    ) -> Result<i64, AppError> {
        let (next,): (i64,) = sqlx::query_as(
            "SELECT COALESCE(MAX(sort_order), -1) + 1
             FROM writer_character_groups WHERE work_id = ?",
        )
        .bind(work_id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(next)
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        group: &CharacterGroup,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO writer_character_groups
             (id, work_id, name, sort_order, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&group.id)
        .bind(&group.work_id)
        .bind(&group.name)
        .bind(group.sort_order)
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
            sqlx::query("UPDATE writer_character_groups SET name = ?, updated_at = ? WHERE id = ?")
                .bind(name)
                .bind(updated_at)
                .bind(id)
                .execute(&mut *conn)
                .await?;

        Ok(result.rows_affected() > 0)
    }

    /// 解散分组：先把角色移到未分组，再删除分组，避免角色被级联删除。
    pub async fn ungroup_characters_in(
        conn: &mut SqliteConnection,
        group_id: &str,
        updated_at: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            "UPDATE writer_characters SET group_id = NULL, updated_at = ?
             WHERE group_id = ?",
        )
        .bind(updated_at)
        .bind(group_id)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM writer_character_groups WHERE id = ?")
            .bind(id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn set_sort_order_in(
        conn: &mut SqliteConnection,
        id: &str,
        sort_order: i64,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_character_groups SET sort_order = ?, updated_at = ? WHERE id = ?",
        )
        .bind(sort_order)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn list_ids_in(
        work_id: &str,
        conn: &mut SqliteConnection,
    ) -> Result<Vec<String>, AppError> {
        let rows: Vec<(String,)> = sqlx::query_as(
            "SELECT id FROM writer_character_groups
             WHERE work_id = ? ORDER BY sort_order ASC, created_at ASC",
        )
        .bind(work_id)
        .fetch_all(&mut *conn)
        .await?;

        Ok(rows.into_iter().map(|row| row.0).collect())
    }
}
