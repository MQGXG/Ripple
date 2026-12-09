use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::character::{Character, CharacterStatus, CharacterSummary};
use crate::domain::character_appearance::CharacterScanTarget;
use crate::error::AppError;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;

const ENTITY_TYPE: &str = "character";

#[derive(sqlx::FromRow)]
struct CharacterRow {
    id: String,
    work_id: String,
    group_id: Option<String>,
    name: String,
    tagline: String,
    aliases_json: String,
    aliases_text: String,
    intro_json: String,
    intro_text: String,
    attributes_json: String,
    profile_document_id: Option<String>,
    color: String,
    sort_order: i64,
    revision: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<CharacterRow> for Character {
    fn from(row: CharacterRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            group_id: row.group_id,
            name: row.name,
            tagline: row.tagline,
            aliases_json: row.aliases_json,
            aliases_text: row.aliases_text,
            intro_json: row.intro_json,
            intro_text: row.intro_text,
            attributes_json: row.attributes_json,
            profile_document_id: row.profile_document_id,
            color: row.color,
            sort_order: row.sort_order,
            revision: row.revision,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            tags: Vec::new(),
        }
    }
}

#[derive(sqlx::FromRow)]
struct CharacterSummaryRow {
    id: String,
    work_id: String,
    group_id: Option<String>,
    name: String,
    tagline: String,
    aliases_json: String,
    intro_preview: String,
    profile_document_id: Option<String>,
    color: String,
    sort_order: i64,
    revision: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<CharacterSummaryRow> for CharacterSummary {
    fn from(row: CharacterSummaryRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            group_id: row.group_id,
            name: row.name,
            tagline: row.tagline,
            aliases_json: row.aliases_json,
            intro_preview: row.intro_preview,
            profile_document_id: row.profile_document_id,
            color: row.color,
            sort_order: row.sort_order,
            revision: row.revision,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
            tags: Vec::new(),
        }
    }
}

#[derive(sqlx::FromRow)]
struct CharacterScanTargetRow {
    id: String,
    name: String,
    aliases_json: String,
}

impl From<CharacterScanTargetRow> for CharacterScanTarget {
    fn from(row: CharacterScanTargetRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            aliases_json: row.aliases_json,
        }
    }
}

pub struct CharacterUpdate<'a> {
    pub id: &'a str,
    pub base_revision: i64,
    pub name: &'a str,
    pub tagline: &'a str,
    pub aliases_json: &'a str,
    pub aliases_text: &'a str,
    pub intro_json: &'a str,
    pub intro_text: &'a str,
    pub attributes_json: &'a str,
    pub profile_document_id: Option<&'a str>,
    pub color: &'a str,
    pub group_id: Option<&'a str>,
    pub sort_order: i64,
    pub updated_at: &'a str,
}

const SELECT_COLUMNS: &str =
    "SELECT id, work_id, group_id, name, tagline, aliases_json, aliases_text,
        intro_json, intro_text, attributes_json, profile_document_id, color,
        sort_order, revision, created_at, updated_at, deleted_at
 FROM writer_characters";

const SUMMARY_COLUMNS: &str = "SELECT id, work_id, group_id, name, tagline, aliases_json,
        substr(intro_text, 1, 120) AS intro_preview, profile_document_id, color,
        sort_order, revision, created_at, updated_at, deleted_at
 FROM writer_characters";

pub struct CharacterRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> CharacterRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        work_id: &str,
        status: CharacterStatus,
    ) -> Result<Vec<CharacterSummary>, AppError> {
        let mut sql = String::from(SUMMARY_COLUMNS);
        sql.push_str(" WHERE work_id = ?");

        match status {
            CharacterStatus::Active => sql.push_str(" AND deleted_at IS NULL"),
            CharacterStatus::Deleted => sql.push_str(" AND deleted_at IS NOT NULL"),
        }

        sql.push_str(" ORDER BY sort_order ASC, created_at ASC");

        let rows: Vec<CharacterSummaryRow> = sqlx::query_as(&sql)
            .bind(work_id)
            .fetch_all(self.pool)
            .await?;
        let mut items: Vec<CharacterSummary> =
            rows.into_iter().map(CharacterSummary::from).collect();

        let ids: Vec<String> = items.iter().map(|item| item.id.clone()).collect();
        let mut tags = TagRepository::new(self.pool)
            .tags_for_entities(ENTITY_TYPE, &ids)
            .await?;

        for item in &mut items {
            item.tags = tags.remove(&item.id).unwrap_or_default();
        }

        Ok(items)
    }

    pub async fn get(&self, id: &str) -> Result<Option<Character>, AppError> {
        self.get_with_deleted(id, false).await
    }

    pub async fn get_any(&self, id: &str) -> Result<Option<Character>, AppError> {
        self.get_with_deleted(id, true).await
    }

    async fn get_with_deleted(
        &self,
        id: &str,
        include_deleted: bool,
    ) -> Result<Option<Character>, AppError> {
        let sql = if include_deleted {
            format!("{SELECT_COLUMNS} WHERE id = ?")
        } else {
            format!("{SELECT_COLUMNS} WHERE id = ? AND deleted_at IS NULL")
        };

        let row: Option<CharacterRow> = sqlx::query_as(&sql)
            .bind(id)
            .fetch_optional(self.pool)
            .await?;

        let Some(row) = row else {
            return Ok(None);
        };

        let mut character = Character::from(row);
        let mut tags = TagRepository::new(self.pool)
            .tags_for_entities(ENTITY_TYPE, std::slice::from_ref(&character.id))
            .await?;
        character.tags = tags.remove(&character.id).unwrap_or_default();

        Ok(Some(character))
    }

    /// 扫描出场时只读取名称与别名，不加载简介与属性，降低长作品扫描成本。
    pub async fn list_scan_targets(
        &self,
        work_id: &str,
    ) -> Result<Vec<CharacterScanTarget>, AppError> {
        let rows: Vec<CharacterScanTargetRow> = sqlx::query_as(
            "SELECT id, name, aliases_json FROM writer_characters
             WHERE work_id = ? AND deleted_at IS NULL
             ORDER BY sort_order ASC, created_at ASC",
        )
        .bind(work_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(CharacterScanTarget::from).collect())
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        character: &Character,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO writer_characters
             (id, work_id, group_id, name, tagline, aliases_json, aliases_text, intro_json,
              intro_text, attributes_json, profile_document_id, color, sort_order, revision,
              created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&character.id)
        .bind(&character.work_id)
        .bind(&character.group_id)
        .bind(&character.name)
        .bind(&character.tagline)
        .bind(&character.aliases_json)
        .bind(&character.aliases_text)
        .bind(&character.intro_json)
        .bind(&character.intro_text)
        .bind(&character.attributes_json)
        .bind(&character.profile_document_id)
        .bind(&character.color)
        .bind(character.sort_order)
        .bind(character.revision)
        .bind(&character.created_at)
        .bind(&character.updated_at)
        .bind(&character.deleted_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    /// 乐观锁更新；旧 revision 返回 false，不写任何字段。
    pub async fn update_in(
        conn: &mut SqliteConnection,
        update: &CharacterUpdate<'_>,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_characters
             SET name = ?, tagline = ?, aliases_json = ?, aliases_text = ?, intro_json = ?,
                 intro_text = ?, attributes_json = ?, profile_document_id = ?, color = ?,
                 group_id = ?, sort_order = ?, revision = revision + 1, updated_at = ?
             WHERE id = ? AND revision = ? AND deleted_at IS NULL",
        )
        .bind(update.name)
        .bind(update.tagline)
        .bind(update.aliases_json)
        .bind(update.aliases_text)
        .bind(update.intro_json)
        .bind(update.intro_text)
        .bind(update.attributes_json)
        .bind(update.profile_document_id)
        .bind(update.color)
        .bind(update.group_id)
        .bind(update.sort_order)
        .bind(update.updated_at)
        .bind(update.id)
        .bind(update.base_revision)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn next_sort_order_in(
        conn: &mut SqliteConnection,
        work_id: &str,
        group_id: Option<&str>,
    ) -> Result<i64, AppError> {
        let value: (i64,) = match group_id {
            Some(group_id) => {
                sqlx::query_as(
                    "SELECT COALESCE(MAX(sort_order), -1) + 1
                     FROM writer_characters WHERE work_id = ? AND group_id = ?",
                )
                .bind(work_id)
                .bind(group_id)
                .fetch_one(&mut *conn)
                .await?
            }
            None => {
                sqlx::query_as(
                    "SELECT COALESCE(MAX(sort_order), -1) + 1
                     FROM writer_characters WHERE work_id = ? AND group_id IS NULL",
                )
                .bind(work_id)
                .fetch_one(&mut *conn)
                .await?
            }
        };

        Ok(value.0)
    }

    pub async fn list_active_ids_in_group(
        &self,
        work_id: &str,
        group_id: Option<&str>,
    ) -> Result<Vec<String>, AppError> {
        let rows: Vec<(String,)> = match group_id {
            Some(group_id) => {
                sqlx::query_as(
                    "SELECT id FROM writer_characters
                     WHERE work_id = ? AND group_id = ? AND deleted_at IS NULL
                     ORDER BY sort_order ASC, created_at ASC",
                )
                .bind(work_id)
                .bind(group_id)
                .fetch_all(self.pool)
                .await?
            }
            None => {
                sqlx::query_as(
                    "SELECT id FROM writer_characters
                     WHERE work_id = ? AND group_id IS NULL AND deleted_at IS NULL
                     ORDER BY sort_order ASC, created_at ASC",
                )
                .bind(work_id)
                .fetch_all(self.pool)
                .await?
            }
        };

        Ok(rows.into_iter().map(|row| row.0).collect())
    }

    pub async fn set_sort_order_in(
        conn: &mut SqliteConnection,
        id: &str,
        sort_order: i64,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_characters SET sort_order = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(sort_order)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn soft_delete_in(
        conn: &mut SqliteConnection,
        id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_characters SET deleted_at = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn restore_in(
        conn: &mut SqliteConnection,
        id: &str,
        sort_order: i64,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_characters
             SET deleted_at = NULL, sort_order = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(sort_order)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn hard_delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result =
            sqlx::query("DELETE FROM writer_characters WHERE id = ? AND deleted_at IS NOT NULL")
                .bind(id)
                .execute(&mut *conn)
                .await?;

        Ok(result.rows_affected() > 0)
    }
}
