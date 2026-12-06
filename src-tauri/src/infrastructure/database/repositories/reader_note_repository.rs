use sqlx::SqlitePool;

use crate::domain::reader_note::ReaderNote;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct ReaderNoteRow {
    id: String,
    book_id: String,
    locator_json: String,
    quote: String,
    content: String,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<ReaderNoteRow> for ReaderNote {
    fn from(row: ReaderNoteRow) -> Self {
        Self {
            id: row.id,
            book_id: row.book_id,
            locator_json: row.locator_json,
            quote: row.quote,
            content: row.content,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT id, book_id, locator_json, quote, content,
        created_at, updated_at, deleted_at
 FROM reader_notes";

pub struct ReaderNoteRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ReaderNoteRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_by_book(&self, book_id: &str) -> Result<Vec<ReaderNote>, AppError> {
        let rows = sqlx::query_as::<_, ReaderNoteRow>(&format!(
            "{SELECT_COLUMNS}
             WHERE book_id = ? AND deleted_at IS NULL
             ORDER BY created_at ASC, id ASC"
        ))
        .bind(book_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(ReaderNote::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<ReaderNote>, AppError> {
        let row = sqlx::query_as::<_, ReaderNoteRow>(&format!(
            "{SELECT_COLUMNS} WHERE id = ? AND deleted_at IS NULL"
        ))
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(ReaderNote::from))
    }

    pub async fn create(&self, note: &ReaderNote) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO reader_notes
             (id, book_id, locator_json, quote, content, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&note.id)
        .bind(&note.book_id)
        .bind(&note.locator_json)
        .bind(&note.quote)
        .bind(&note.content)
        .bind(&note.created_at)
        .bind(&note.updated_at)
        .bind(&note.deleted_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn update_content(
        &self,
        id: &str,
        content: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE reader_notes
             SET content = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(content)
        .bind(updated_at)
        .bind(id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn soft_delete(&self, id: &str, deleted_at: &str) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE reader_notes
             SET deleted_at = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(deleted_at)
        .bind(id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}
