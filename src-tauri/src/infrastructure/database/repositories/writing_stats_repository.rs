use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::stats::{NewWritingSession, WorkWritingStat, WritingSessionRow, WritingTotals};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct SessionRow {
    started_at: String,
    duration_seconds: i64,
    characters_written: i64,
}

#[derive(sqlx::FromRow)]
struct WorkRow {
    work_id: String,
    title: String,
    word_count: i64,
    characters: i64,
    seconds: i64,
    sessions: i64,
    last_written_at: Option<String>,
}

#[derive(sqlx::FromRow)]
struct DocumentRow {
    work_id: Option<String>,
}

/// 文档是否存在，以及它当前归属的作品。
pub struct DocumentContext {
    pub work_id: Option<String>,
}

pub struct WritingStatsRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WritingStatsRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    /// 返回 `None` 表示文档不存在；`Some` 中的 `work_id` 可以为空。
    pub async fn document_context(
        &self,
        document_id: &str,
    ) -> Result<Option<DocumentContext>, AppError> {
        let row =
            sqlx::query_as::<_, DocumentRow>("SELECT work_id FROM documents WHERE id = ? LIMIT 1")
                .bind(document_id)
                .fetch_optional(self.pool)
                .await?;

        Ok(row.map(|row| DocumentContext {
            work_id: row.work_id,
        }))
    }

    pub async fn insert_session(&self, session: &NewWritingSession) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO writing_sessions
             (id, document_id, work_id, started_at, ended_at, duration_seconds, characters_written, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&session.document_id)
        .bind(&session.work_id)
        .bind(&session.started_at)
        .bind(&session.ended_at)
        .bind(session.duration_seconds)
        .bind(session.characters_written)
        .bind(&session.started_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn sessions_since(&self, since: &str) -> Result<Vec<WritingSessionRow>, AppError> {
        let rows = sqlx::query_as::<_, SessionRow>(
            "SELECT started_at, duration_seconds, characters_written
             FROM writing_sessions
             WHERE started_at >= ?
             ORDER BY started_at ASC",
        )
        .bind(since)
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| WritingSessionRow {
                started_at: row.started_at,
                duration_seconds: row.duration_seconds,
                characters_written: row.characters_written,
            })
            .collect())
    }

    pub async fn totals(&self) -> Result<WritingTotals, AppError> {
        let row = sqlx::query_as::<_, (i64, i64, i64)>(
            "SELECT COALESCE(SUM(duration_seconds), 0),
                    COALESCE(SUM(characters_written), 0),
                    COUNT(*)
             FROM writing_sessions",
        )
        .fetch_one(self.pool)
        .await?;

        Ok(WritingTotals {
            seconds: row.0,
            characters: row.1,
            sessions: row.2,
        })
    }

    /// 当前未删除章节的总字数，用于「全书字数」展示。
    pub async fn current_words(&self) -> Result<i64, AppError> {
        let words = sqlx::query_scalar::<_, i64>(
            "SELECT COALESCE(SUM(word_count), 0)
             FROM documents
             WHERE deleted_at IS NULL",
        )
        .fetch_one(self.pool)
        .await?;

        Ok(words)
    }

    /// 按作品聚合当前字数与累计码字。没有码字记录的作品也会返回当前字数。
    pub async fn work_stats(&self, limit: i64) -> Result<Vec<WorkWritingStat>, AppError> {
        let rows = sqlx::query_as::<_, WorkRow>(
            "SELECT w.id AS work_id,
                    w.title AS title,
                    COALESCE(d.word_count, 0) AS word_count,
                    COALESCE(s.characters, 0) AS characters,
                    COALESCE(s.seconds, 0) AS seconds,
                    COALESCE(s.sessions, 0) AS sessions,
                    s.last_written_at AS last_written_at
             FROM writer_works w
             LEFT JOIN (
                 SELECT work_id, SUM(word_count) AS word_count
                 FROM documents
                 WHERE deleted_at IS NULL AND work_id IS NOT NULL
                 GROUP BY work_id
             ) d ON d.work_id = w.id
             LEFT JOIN (
                 SELECT work_id,
                        SUM(characters_written) AS characters,
                        SUM(duration_seconds) AS seconds,
                        COUNT(*) AS sessions,
                        MAX(ended_at) AS last_written_at
                 FROM writing_sessions
                 WHERE work_id IS NOT NULL
                 GROUP BY work_id
             ) s ON s.work_id = w.id
             WHERE w.deleted_at IS NULL
             ORDER BY word_count DESC, characters DESC, w.title ASC
             LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| WorkWritingStat {
                work_id: row.work_id,
                title: row.title,
                word_count: row.word_count,
                characters: row.characters,
                seconds: row.seconds,
                sessions: row.sessions,
                last_written_at: row.last_written_at,
            })
            .collect())
    }
}
