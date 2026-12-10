use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::character_relation::CharacterRelation;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct CharacterRelationRow {
    id: String,
    work_id: String,
    from_character_id: String,
    to_character_id: String,
    from_name: String,
    to_name: String,
    from_label: String,
    to_label: String,
    description: String,
    sort_order: i64,
    created_at: String,
    updated_at: String,
}

impl From<CharacterRelationRow> for CharacterRelation {
    fn from(row: CharacterRelationRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            from_character_id: row.from_character_id,
            to_character_id: row.to_character_id,
            from_name: row.from_name,
            to_name: row.to_name,
            from_label: row.from_label,
            to_label: row.to_label,
            description: row.description,
            sort_order: row.sort_order,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT r.id, r.work_id, r.from_character_id, r.to_character_id,
        f.name AS from_name, t.name AS to_name,
        r.from_label, r.to_label, r.description, r.sort_order, r.created_at, r.updated_at
 FROM character_relations r
 JOIN writer_characters f ON f.id = r.from_character_id
 JOIN writer_characters t ON t.id = r.to_character_id";

pub struct CharacterRelationRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> CharacterRelationRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, work_id: &str) -> Result<Vec<CharacterRelation>, AppError> {
        let rows: Vec<CharacterRelationRow> = sqlx::query_as(&format!(
            "{SELECT_COLUMNS} WHERE r.work_id = ?
             ORDER BY r.sort_order ASC, r.created_at ASC, r.id ASC"
        ))
        .bind(work_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(CharacterRelation::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<CharacterRelation>, AppError> {
        let row: Option<CharacterRelationRow> =
            sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE r.id = ?"))
                .bind(id)
                .fetch_optional(self.pool)
                .await?;

        Ok(row.map(CharacterRelation::from))
    }

    pub async fn pair_exists(
        &self,
        work_id: &str,
        from_character_id: &str,
        to_character_id: &str,
    ) -> Result<bool, AppError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM character_relations
             WHERE work_id = ? AND from_character_id = ? AND to_character_id = ?",
        )
        .bind(work_id)
        .bind(from_character_id)
        .bind(to_character_id)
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
             FROM character_relations WHERE work_id = ?",
        )
        .bind(work_id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(next)
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        relation: &CharacterRelation,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO character_relations
             (id, work_id, from_character_id, to_character_id, from_label, to_label, description,
              sort_order, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&relation.id)
        .bind(&relation.work_id)
        .bind(&relation.from_character_id)
        .bind(&relation.to_character_id)
        .bind(&relation.from_label)
        .bind(&relation.to_label)
        .bind(&relation.description)
        .bind(relation.sort_order)
        .bind(&relation.created_at)
        .bind(&relation.updated_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn update_in(
        conn: &mut SqliteConnection,
        id: &str,
        from_label: &str,
        to_label: &str,
        description: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE character_relations
             SET from_label = ?, to_label = ?, description = ?, updated_at = ?
             WHERE id = ?",
        )
        .bind(from_label)
        .bind(to_label)
        .bind(description)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM character_relations WHERE id = ?")
            .bind(id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}
