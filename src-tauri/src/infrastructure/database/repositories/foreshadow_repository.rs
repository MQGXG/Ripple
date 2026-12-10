use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::foreshadow::{Foreshadow, ForeshadowStatus};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct ForeshadowRow {
    id: String,
    work_id: String,
    title: String,
    description: String,
    status: String,
    planted_locator_json: Option<String>,
    recovered_locator_json: Option<String>,
    sort_order: i64,
    revision: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl TryFrom<ForeshadowRow> for Foreshadow {
    type Error = AppError;

    fn try_from(row: ForeshadowRow) -> Result<Self, Self::Error> {
        let status = ForeshadowStatus::parse(&row.status).ok_or_else(|| {
            AppError::business("FORESHADOW_INVALID_INPUT", "伏笔状态已损坏，无法读取")
        })?;

        Ok(Self {
            id: row.id,
            work_id: row.work_id,
            title: row.title,
            description: row.description,
            status,
            planted_locator_json: row.planted_locator_json,
            recovered_locator_json: row.recovered_locator_json,
            sort_order: row.sort_order,
            revision: row.revision,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        })
    }
}

pub struct ForeshadowUpdate<'a> {
    pub id: &'a str,
    pub base_revision: i64,
    pub title: &'a str,
    pub description: &'a str,
    pub status: &'a str,
    pub planted_locator_json: Option<&'a str>,
    pub recovered_locator_json: Option<&'a str>,
    pub updated_at: &'a str,
}

const SELECT_COLUMNS: &str = "SELECT id, work_id, title, description, status,
        planted_locator_json, recovered_locator_json, sort_order, revision,
        created_at, updated_at, deleted_at
 FROM writer_foreshadows";

pub struct ForeshadowRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ForeshadowRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    /// 按状态过滤活动伏笔；`status` 为 None 时返回全部状态。
    pub async fn list(
        &self,
        work_id: &str,
        status: Option<ForeshadowStatus>,
        deleted: bool,
    ) -> Result<Vec<Foreshadow>, AppError> {
        let mut sql = String::from(SELECT_COLUMNS);
        sql.push_str(" WHERE work_id = ? AND deleted_at IS ");
        sql.push_str(if deleted { "NOT NULL" } else { "NULL" });

        if status.is_some() {
            sql.push_str(" AND status = ?");
        }

        sql.push_str(" ORDER BY sort_order ASC, created_at ASC");

        let mut query = sqlx::query_as::<_, ForeshadowRow>(&sql).bind(work_id);

        if let Some(status) = status {
            query = query.bind(status.as_str());
        }

        let rows = query.fetch_all(self.pool).await?;
        rows.into_iter().map(Foreshadow::try_from).collect()
    }

    pub async fn get(&self, id: &str) -> Result<Option<Foreshadow>, AppError> {
        self.get_with_deleted(id, false).await
    }

    pub async fn get_any(&self, id: &str) -> Result<Option<Foreshadow>, AppError> {
        self.get_with_deleted(id, true).await
    }

    async fn get_with_deleted(
        &self,
        id: &str,
        include_deleted: bool,
    ) -> Result<Option<Foreshadow>, AppError> {
        let sql = if include_deleted {
            format!("{SELECT_COLUMNS} WHERE id = ?")
        } else {
            format!("{SELECT_COLUMNS} WHERE id = ? AND deleted_at IS NULL")
        };

        let row: Option<ForeshadowRow> = sqlx::query_as(&sql)
            .bind(id)
            .fetch_optional(self.pool)
            .await?;

        row.map(Foreshadow::try_from).transpose()
    }

    pub async fn next_sort_order_in(
        conn: &mut SqliteConnection,
        work_id: &str,
    ) -> Result<i64, AppError> {
        let value: (i64,) = sqlx::query_as(
            "SELECT COALESCE(MAX(sort_order), -1) + 1
             FROM writer_foreshadows WHERE work_id = ?",
        )
        .bind(work_id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(value.0)
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        foreshadow: &Foreshadow,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO writer_foreshadows
             (id, work_id, title, description, status, planted_locator_json,
              recovered_locator_json, sort_order, revision, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&foreshadow.id)
        .bind(&foreshadow.work_id)
        .bind(&foreshadow.title)
        .bind(&foreshadow.description)
        .bind(foreshadow.status.as_str())
        .bind(&foreshadow.planted_locator_json)
        .bind(&foreshadow.recovered_locator_json)
        .bind(foreshadow.sort_order)
        .bind(foreshadow.revision)
        .bind(&foreshadow.created_at)
        .bind(&foreshadow.updated_at)
        .bind(&foreshadow.deleted_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    /// 乐观锁更新；旧 revision 返回 false，不写任何字段。
    pub async fn update_in(
        conn: &mut SqliteConnection,
        update: &ForeshadowUpdate<'_>,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_foreshadows
             SET title = ?, description = ?, status = ?, planted_locator_json = ?,
                 recovered_locator_json = ?, revision = revision + 1, updated_at = ?
             WHERE id = ? AND revision = ? AND deleted_at IS NULL",
        )
        .bind(update.title)
        .bind(update.description)
        .bind(update.status)
        .bind(update.planted_locator_json)
        .bind(update.recovered_locator_json)
        .bind(update.updated_at)
        .bind(update.id)
        .bind(update.base_revision)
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
            "UPDATE writer_foreshadows SET deleted_at = ?, updated_at = ?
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
            "UPDATE writer_foreshadows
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
            sqlx::query("DELETE FROM writer_foreshadows WHERE id = ? AND deleted_at IS NOT NULL")
                .bind(id)
                .execute(&mut *conn)
                .await?;

        Ok(result.rows_affected() > 0)
    }
}
