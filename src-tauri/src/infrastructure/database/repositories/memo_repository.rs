use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::memo::{Memo, MemoStatus, MemoSummary};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct MemoRow {
    id: String,
    title: String,
    content_json: String,
    content_text: String,
    word_count: i64,
    revision: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<MemoRow> for Memo {
    fn from(row: MemoRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            content_json: row.content_json,
            content_text: row.content_text,
            word_count: row.word_count,
            revision: row.revision,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct MemoSummaryRow {
    id: String,
    title: String,
    preview: String,
    word_count: i64,
    revision: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<MemoSummaryRow> for MemoSummary {
    fn from(row: MemoSummaryRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            preview: row.preview,
            word_count: row.word_count,
            revision: row.revision,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT id, title, content_json, content_text, word_count,
        revision, created_at, updated_at, deleted_at
 FROM memos";

const SUMMARY_COLUMNS: &str = "SELECT id, title,
        substr(content_text, 1, 120) AS preview,
        word_count, revision, created_at, updated_at, deleted_at
 FROM memos";

pub struct MemoRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> MemoRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        status: MemoStatus,
        query_text: Option<&str>,
        limit: i64,
        offset: i64,
    ) -> Result<Vec<MemoSummary>, AppError> {
        let mut sql = String::from(SUMMARY_COLUMNS);
        sql.push_str(" WHERE 1 = 1");

        match status {
            MemoStatus::Active => sql.push_str(" AND deleted_at IS NULL"),
            MemoStatus::Deleted => sql.push_str(" AND deleted_at IS NOT NULL"),
        }

        if query_text.is_some() {
            // 列表内过滤同时匹配标题与正文，避免用户还要区分搜索范围。
            sql.push_str(" AND (title LIKE ? ESCAPE '\\' OR content_text LIKE ? ESCAPE '\\')");
        }

        match status {
            MemoStatus::Active => {
                sql.push_str(" ORDER BY updated_at DESC, id DESC LIMIT ? OFFSET ?")
            }
            MemoStatus::Deleted => {
                sql.push_str(" ORDER BY deleted_at DESC, id DESC LIMIT ? OFFSET ?")
            }
        }

        let mut query = sqlx::query_as::<_, MemoSummaryRow>(&sql);

        if let Some(query_text) = query_text {
            let pattern = like_pattern(query_text);
            query = query.bind(pattern.clone()).bind(pattern);
        }

        query = query.bind(limit).bind(offset);

        let rows = query.fetch_all(self.pool).await?;
        Ok(rows.into_iter().map(MemoSummary::from).collect())
    }

    pub async fn count(
        &self,
        status: MemoStatus,
        query_text: Option<&str>,
    ) -> Result<i64, AppError> {
        let mut sql = String::from("SELECT COUNT(*) FROM memos WHERE 1 = 1");

        match status {
            MemoStatus::Active => sql.push_str(" AND deleted_at IS NULL"),
            MemoStatus::Deleted => sql.push_str(" AND deleted_at IS NOT NULL"),
        }

        if query_text.is_some() {
            sql.push_str(" AND (title LIKE ? ESCAPE '\\' OR content_text LIKE ? ESCAPE '\\')");
        }

        let mut query = sqlx::query_scalar::<_, i64>(&sql);

        if let Some(query_text) = query_text {
            let pattern = like_pattern(query_text);
            query = query.bind(pattern.clone()).bind(pattern);
        }

        Ok(query.fetch_one(self.pool).await?)
    }

    pub async fn get(&self, id: &str) -> Result<Option<Memo>, AppError> {
        let row: Option<MemoRow> = sqlx::query_as(&format!(
            "{SELECT_COLUMNS} WHERE id = ? AND deleted_at IS NULL"
        ))
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(Memo::from))
    }

    pub async fn get_any(&self, id: &str) -> Result<Option<Memo>, AppError> {
        let row: Option<MemoRow> = sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE id = ?"))
            .bind(id)
            .fetch_optional(self.pool)
            .await?;

        Ok(row.map(Memo::from))
    }

    pub async fn create_in(conn: &mut SqliteConnection, memo: &Memo) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO memos
             (id, title, content_json, content_text, word_count, revision,
              created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&memo.id)
        .bind(&memo.title)
        .bind(&memo.content_json)
        .bind(&memo.content_text)
        .bind(memo.word_count)
        .bind(memo.revision)
        .bind(&memo.created_at)
        .bind(&memo.updated_at)
        .bind(&memo.deleted_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    /// 乐观锁更新正文；旧 revision 返回 false，不写任何字段。
    pub async fn update_content_in(
        conn: &mut SqliteConnection,
        id: &str,
        base_revision: i64,
        content_json: &str,
        content_text: &str,
        word_count: i64,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE memos
             SET content_json = ?, content_text = ?, word_count = ?,
                 revision = revision + 1, updated_at = ?
             WHERE id = ? AND revision = ? AND deleted_at IS NULL",
        )
        .bind(content_json)
        .bind(content_text)
        .bind(word_count)
        .bind(updated_at)
        .bind(id)
        .bind(base_revision)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn rename_in(
        conn: &mut SqliteConnection,
        id: &str,
        title: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE memos SET title = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(title)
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
            "UPDATE memos SET deleted_at = ?, updated_at = ?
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
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE memos SET deleted_at = NULL, updated_at = ?
             WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn hard_delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM memos WHERE id = ? AND deleted_at IS NOT NULL")
            .bind(id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

fn like_pattern(query: &str) -> String {
    let escaped = query
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");

    format!("%{escaped}%")
}
