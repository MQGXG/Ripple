use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::character_appearance::{
    CharacterAppearance, CharacterAppearanceOverview, DocumentScanSource, NewCharacterAppearance,
};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct DocumentScanSourceRow {
    id: String,
    content_text: String,
}

impl From<DocumentScanSourceRow> for DocumentScanSource {
    fn from(row: DocumentScanSourceRow) -> Self {
        Self {
            id: row.id,
            content_text: row.content_text,
        }
    }
}

pub struct CharacterAppearanceRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> CharacterAppearanceRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_documents_for_work(
        &self,
        work_id: &str,
    ) -> Result<Vec<DocumentScanSource>, AppError> {
        let rows: Vec<DocumentScanSourceRow> = sqlx::query_as(
            "SELECT id, content_text FROM documents
             WHERE work_id = ? AND deleted_at IS NULL
             ORDER BY sort_order ASC, created_at ASC, id ASC",
        )
        .bind(work_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(DocumentScanSource::from).collect())
    }

    /// 重新扫描时整部作品覆盖，避免旧章节残留。
    pub async fn replace_for_work_in(
        conn: &mut SqliteConnection,
        work_id: &str,
        rows: &[NewCharacterAppearance],
    ) -> Result<(), AppError> {
        sqlx::query("DELETE FROM character_appearances WHERE work_id = ?")
            .bind(work_id)
            .execute(&mut *conn)
            .await?;

        for row in rows {
            sqlx::query(
                "INSERT INTO character_appearances
                 (character_id, document_id, work_id, occurrence_count, first_offset, updated_at)
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&row.character_id)
            .bind(&row.document_id)
            .bind(&row.work_id)
            .bind(row.occurrence_count)
            .bind(row.first_offset)
            .bind(chrono::Utc::now().to_rfc3339())
            .execute(&mut *conn)
            .await?;
        }

        Ok(())
    }

    pub async fn overview_for_work(
        &self,
        work_id: &str,
    ) -> Result<Vec<CharacterAppearanceOverview>, AppError> {
        let rows: Vec<(String, i64, i64)> = sqlx::query_as(
            "SELECT character_id, COUNT(*), COALESCE(SUM(occurrence_count), 0)
             FROM character_appearances
             WHERE work_id = ?
             GROUP BY character_id
             ORDER BY SUM(occurrence_count) DESC, character_id ASC",
        )
        .bind(work_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(
                |(character_id, document_count, total_count)| CharacterAppearanceOverview {
                    character_id,
                    document_count,
                    total_count,
                },
            )
            .collect())
    }

    pub async fn list_for_character(
        &self,
        character_id: &str,
    ) -> Result<Vec<CharacterAppearance>, AppError> {
        let rows: Vec<(String, String, i64, Option<i64>)> = sqlx::query_as(
            "SELECT a.document_id, d.title, a.occurrence_count, a.first_offset
             FROM character_appearances a
             JOIN documents d ON d.id = a.document_id
             WHERE a.character_id = ? AND d.deleted_at IS NULL
             ORDER BY d.sort_order ASC, d.created_at ASC, d.id ASC",
        )
        .bind(character_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(
                |(document_id, document_title, occurrence_count, first_offset)| {
                    CharacterAppearance {
                        document_id,
                        document_title,
                        occurrence_count,
                        first_offset,
                    }
                },
            )
            .collect())
    }
}
