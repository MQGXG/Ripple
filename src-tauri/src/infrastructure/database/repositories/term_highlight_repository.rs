use sqlx::SqlitePool;

use crate::domain::term_highlight::{ContentColorSettings, TermHighlight};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct TermHighlightRow {
    id: String,
    book_id: Option<String>,
    color: String,
    terms_json: String,
    created_at: String,
    updated_at: String,
}

#[derive(sqlx::FromRow)]
struct ContentColorSettingsRow {
    enabled: i64,
    quote: i64,
    bracket: i64,
    punctuation: i64,
    number: i64,
    english: i64,
    marker: i64,
    quote_color: String,
    bracket_color: String,
    punctuation_color: String,
    number_color: String,
    english_color: String,
    marker_color: String,
}

impl TryFrom<TermHighlightRow> for TermHighlight {
    type Error = AppError;

    fn try_from(row: TermHighlightRow) -> Result<Self, Self::Error> {
        let terms = serde_json::from_str::<Vec<String>>(&row.terms_json)
            .map_err(|_| AppError::business("TERM_HIGHLIGHT_INVALID_INPUT", "上色术语数据损坏"))?;

        Ok(Self {
            id: row.id,
            book_id: row.book_id,
            color: row.color,
            terms,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

const SELECT_COLUMNS: &str = "SELECT id, book_id, color, terms_json, created_at, updated_at
     FROM term_highlights";

pub struct TermHighlightRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> TermHighlightRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_all(&self) -> Result<Vec<TermHighlight>, AppError> {
        let rows = sqlx::query_as::<_, TermHighlightRow>(
            "SELECT id, book_id, color, terms_json, created_at, updated_at
             FROM term_highlights ORDER BY created_at ASC, id ASC",
        )
        .fetch_all(self.pool)
        .await?;

        rows.into_iter()
            .map(TermHighlight::try_from)
            .collect::<Result<Vec<_>, _>>()
    }

    pub async fn list(&self, book_id: Option<&str>) -> Result<Vec<TermHighlight>, AppError> {
        let rows = match book_id {
            Some(book_id) => {
                sqlx::query_as::<_, TermHighlightRow>(&format!(
                    "{SELECT_COLUMNS}
                     WHERE (book_id IS NULL OR book_id = ?)
                       AND (book_id IS NULL OR EXISTS (
                         SELECT 1 FROM books b WHERE b.id = term_highlights.book_id AND b.deleted_at IS NULL
                       ))
                     ORDER BY created_at ASC, id ASC"
                ))
                .bind(book_id)
                .fetch_all(self.pool)
                .await?
            }
            None => {
                sqlx::query_as::<_, TermHighlightRow>(&format!(
                    "{SELECT_COLUMNS} WHERE book_id IS NULL ORDER BY created_at ASC, id ASC"
                ))
                .fetch_all(self.pool)
                .await?
            }
        };

        rows.into_iter()
            .map(TermHighlight::try_from)
            .collect::<Result<Vec<_>, _>>()
    }

    pub async fn count(&self, book_id: Option<&str>) -> Result<i64, AppError> {
        let count = match book_id {
            Some(book_id) => {
                sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM term_highlights WHERE book_id = ?",
                )
                .bind(book_id)
                .fetch_one(self.pool)
                .await?
            }
            None => {
                sqlx::query_scalar::<_, i64>(
                    "SELECT COUNT(*) FROM term_highlights WHERE book_id IS NULL",
                )
                .fetch_one(self.pool)
                .await?
            }
        };

        Ok(count)
    }

    pub async fn get(&self, id: &str) -> Result<Option<TermHighlight>, AppError> {
        let row = sqlx::query_as::<_, TermHighlightRow>(
            "SELECT id, book_id, color, terms_json, created_at, updated_at
             FROM term_highlights WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        row.map(TermHighlight::try_from).transpose()
    }

    pub async fn create(&self, highlight: &TermHighlight) -> Result<(), AppError> {
        let terms_json = serde_json::to_string(&highlight.terms)
            .map_err(|_| AppError::business("TERM_HIGHLIGHT_INVALID_INPUT", "术语序列化失败"))?;

        sqlx::query(
            "INSERT INTO term_highlights
             (id, book_id, color, terms_json, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?)",
        )
        .bind(&highlight.id)
        .bind(&highlight.book_id)
        .bind(&highlight.color)
        .bind(terms_json)
        .bind(&highlight.created_at)
        .bind(&highlight.updated_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn update(&self, highlight: &TermHighlight) -> Result<bool, AppError> {
        let terms_json = serde_json::to_string(&highlight.terms)
            .map_err(|_| AppError::business("TERM_HIGHLIGHT_INVALID_INPUT", "术语序列化失败"))?;

        let result = sqlx::query(
            "UPDATE term_highlights
             SET book_id = ?, color = ?, terms_json = ?, updated_at = ?
             WHERE id = ?",
        )
        .bind(&highlight.book_id)
        .bind(&highlight.color)
        .bind(terms_json)
        .bind(&highlight.updated_at)
        .bind(&highlight.id)
        .execute(self.pool)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn delete(&self, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM term_highlights WHERE id = ?")
            .bind(id)
            .execute(self.pool)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn content_color_settings(&self) -> Result<ContentColorSettings, AppError> {
        let row = sqlx::query_as::<_, ContentColorSettingsRow>(
            "SELECT enabled, quote, bracket, punctuation, number, english, marker,
                    quote_color, bracket_color, punctuation_color, number_color, english_color, marker_color
             FROM content_color_settings WHERE id = 'default'",
        )
        .fetch_optional(self.pool)
        .await?;

        Ok(row
            .map(|row| ContentColorSettings {
                enabled: row.enabled != 0,
                quote: row.quote != 0,
                bracket: row.bracket != 0,
                punctuation: row.punctuation != 0,
                number: row.number != 0,
                english: row.english != 0,
                marker: row.marker != 0,
                quote_color: row.quote_color,
                bracket_color: row.bracket_color,
                punctuation_color: row.punctuation_color,
                number_color: row.number_color,
                english_color: row.english_color,
                marker_color: row.marker_color,
            })
            .unwrap_or_default())
    }

    pub async fn save_content_color_settings(
        &self,
        settings: &ContentColorSettings,
        updated_at: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO content_color_settings
             (id, enabled, quote, bracket, punctuation, number, english, marker,
              quote_color, bracket_color, punctuation_color, number_color, english_color, marker_color, updated_at)
             VALUES ('default', ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
             ON CONFLICT(id) DO UPDATE SET
               enabled = excluded.enabled,
               quote = excluded.quote,
               bracket = excluded.bracket,
               punctuation = excluded.punctuation,
               number = excluded.number,
               english = excluded.english,
               marker = excluded.marker,
               quote_color = excluded.quote_color,
               bracket_color = excluded.bracket_color,
               punctuation_color = excluded.punctuation_color,
               number_color = excluded.number_color,
               english_color = excluded.english_color,
               marker_color = excluded.marker_color,
               updated_at = excluded.updated_at",
        )
        .bind(i64::from(settings.enabled))
        .bind(i64::from(settings.quote))
        .bind(i64::from(settings.bracket))
        .bind(i64::from(settings.punctuation))
        .bind(i64::from(settings.number))
        .bind(i64::from(settings.english))
        .bind(i64::from(settings.marker))
        .bind(&settings.quote_color)
        .bind(&settings.bracket_color)
        .bind(&settings.punctuation_color)
        .bind(&settings.number_color)
        .bind(&settings.english_color)
        .bind(&settings.marker_color)
        .bind(updated_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }
}
