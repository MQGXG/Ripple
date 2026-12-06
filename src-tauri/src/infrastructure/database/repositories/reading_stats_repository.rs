use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::stats::{
    BookReadingStat, ContentCounts, FormatReadingStat, NewReadingSession, ReadingGoal,
    ReadingSessionRow, ReadingTotals, RecentReading,
};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct SessionRow {
    started_at: String,
    duration_seconds: i64,
    characters_read: i64,
}

#[derive(sqlx::FromRow)]
struct CountsRow {
    books: i64,
    books_started: i64,
    books_finished: i64,
    excerpts: i64,
    notes: i64,
    tags: i64,
    highlights: i64,
    bookmarks: i64,
}

#[derive(sqlx::FromRow)]
struct TopBookRow {
    book_id: String,
    title: String,
    seconds: i64,
    sessions: i64,
    characters: i64,
    pages: i64,
    progress_percent: f64,
    last_read_at: Option<String>,
}

#[derive(sqlx::FromRow)]
struct RecentRow {
    book_id: String,
    title: String,
    progress_percent: f64,
    last_read_at: String,
}

#[derive(sqlx::FromRow)]
struct GoalRow {
    period: String,
    target_seconds: i64,
}

#[derive(sqlx::FromRow)]
struct FormatRow {
    format: String,
    seconds: i64,
    characters: i64,
    pages: i64,
    sessions: i64,
    reading_speed: f64,
}

pub struct ReadingStatsRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ReadingStatsRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn book_exists(&self, book_id: &str) -> Result<bool, AppError> {
        let exists = sqlx::query_scalar::<_, i64>(
            "SELECT EXISTS(SELECT 1 FROM books WHERE id = ? AND deleted_at IS NULL)",
        )
        .bind(book_id)
        .fetch_one(self.pool)
        .await?;

        Ok(exists == 1)
    }

    pub async fn insert_session(&self, session: &NewReadingSession) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO reading_sessions
             (id, book_id, started_at, ended_at, duration_seconds, characters_read, pages_read, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(Uuid::new_v4().to_string())
        .bind(&session.book_id)
        .bind(&session.started_at)
        .bind(&session.ended_at)
        .bind(session.duration_seconds)
        .bind(session.characters_read)
        .bind(session.pages_read)
        .bind(&session.started_at)
        .execute(self.pool)
        .await?;

        Ok(())
    }

    pub async fn sessions_since(&self, since: &str) -> Result<Vec<ReadingSessionRow>, AppError> {
        let rows = sqlx::query_as::<_, SessionRow>(
            "SELECT started_at, duration_seconds, characters_read
             FROM reading_sessions
             WHERE started_at >= ?
             ORDER BY started_at ASC",
        )
        .bind(since)
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| ReadingSessionRow {
                started_at: row.started_at,
                duration_seconds: row.duration_seconds,
                characters_read: row.characters_read,
            })
            .collect())
    }

    pub async fn content_counts(&self) -> Result<ContentCounts, AppError> {
        let row = sqlx::query_as::<_, CountsRow>(
            "SELECT
               (SELECT COUNT(*) FROM books WHERE deleted_at IS NULL) AS books,
               (SELECT COUNT(*) FROM reading_progress rp
                  JOIN books b ON b.id = rp.book_id AND b.deleted_at IS NULL) AS books_started,
               (SELECT COUNT(*) FROM reading_progress rp
                  JOIN books b ON b.id = rp.book_id AND b.deleted_at IS NULL
                  WHERE rp.progress_percent >= 0.99) AS books_finished,
               (SELECT COUNT(*) FROM excerpts WHERE deleted_at IS NULL) AS excerpts,
               (SELECT COUNT(*) FROM notes WHERE deleted_at IS NULL) AS notes,
               (SELECT COUNT(*) FROM (
                  SELECT t.id FROM tags t
                    JOIN entity_tags et ON et.tag_id = t.id AND et.entity_type = 'excerpt'
                    JOIN excerpts e ON e.id = et.entity_id AND e.deleted_at IS NULL
                  UNION
                  SELECT t.id FROM tags t
                    JOIN entity_tags et ON et.tag_id = t.id AND et.entity_type = 'note'
                    JOIN notes n ON n.id = et.entity_id AND n.deleted_at IS NULL
                )) AS tags,
               (SELECT COUNT(*) FROM highlights WHERE deleted_at IS NULL) AS highlights,
               (SELECT COUNT(*) FROM bookmarks WHERE deleted_at IS NULL) AS bookmarks",
        )
        .fetch_one(self.pool)
        .await?;

        Ok(ContentCounts {
            books: row.books,
            books_started: row.books_started,
            books_finished: row.books_finished,
            excerpts: row.excerpts,
            notes: row.notes,
            tags: row.tags,
            highlights: row.highlights,
            bookmarks: row.bookmarks,
        })
    }

    pub async fn totals(&self) -> Result<ReadingTotals, AppError> {
        let row = sqlx::query_as::<_, (i64, i64, i64, i64)>(
            "SELECT COALESCE(SUM(duration_seconds), 0),
                    COALESCE(SUM(characters_read), 0),
                    COALESCE(SUM(pages_read), 0),
                    COUNT(*)
             FROM reading_sessions",
        )
        .fetch_one(self.pool)
        .await?;

        Ok(ReadingTotals {
            seconds: row.0,
            characters: row.1,
            pages: row.2,
            sessions: row.3,
        })
    }

    pub async fn book_stats(&self, limit: i64) -> Result<Vec<BookReadingStat>, AppError> {
        let rows = sqlx::query_as::<_, TopBookRow>(
            "SELECT s.book_id,
                    b.title,
                    SUM(s.duration_seconds) AS seconds,
                    COUNT(*) AS sessions,
                    SUM(s.characters_read) AS characters,
                    SUM(s.pages_read) AS pages,
                    COALESCE(rp.progress_percent, 0.0) AS progress_percent,
                    rp.last_read_at AS last_read_at
             FROM reading_sessions s
             JOIN books b ON b.id = s.book_id AND b.deleted_at IS NULL
             LEFT JOIN reading_progress rp ON rp.book_id = s.book_id
             GROUP BY s.book_id, b.title, rp.progress_percent, rp.last_read_at
             ORDER BY seconds DESC, b.title ASC
             LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| BookReadingStat {
                book_id: row.book_id,
                title: row.title,
                seconds: row.seconds,
                sessions: row.sessions,
                characters: row.characters,
                pages: row.pages,
                progress_percent: row.progress_percent,
                last_read_at: row.last_read_at,
            })
            .collect())
    }

    pub async fn goals(&self) -> Result<Vec<ReadingGoal>, AppError> {
        let rows = sqlx::query_as::<_, GoalRow>(
            "SELECT period, target_seconds FROM reading_goals ORDER BY period ASC",
        )
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| ReadingGoal {
                period: row.period,
                target_seconds: row.target_seconds,
            })
            .collect())
    }

    pub async fn set_goals(&self, goals: &[ReadingGoal], updated_at: &str) -> Result<(), AppError> {
        let mut transaction = self.pool.begin().await?;

        for goal in goals {
            sqlx::query(
                "INSERT INTO reading_goals (period, target_seconds, updated_at)
                 VALUES (?, ?, ?)
                 ON CONFLICT(period) DO UPDATE SET
                   target_seconds = excluded.target_seconds,
                   updated_at = excluded.updated_at",
            )
            .bind(&goal.period)
            .bind(goal.target_seconds)
            .bind(updated_at)
            .execute(&mut *transaction)
            .await?;
        }

        transaction.commit().await?;

        Ok(())
    }

    pub async fn format_stats(&self) -> Result<Vec<FormatReadingStat>, AppError> {
        let rows = sqlx::query_as::<_, FormatRow>(
            "SELECT b.source_format AS format,
                    SUM(s.duration_seconds) AS seconds,
                    SUM(s.characters_read) AS characters,
                    SUM(s.pages_read) AS pages,
                    COUNT(*) AS sessions,
                    CASE
                      WHEN SUM(CASE WHEN s.characters_read > 0 THEN s.duration_seconds ELSE 0 END) > 0
                      THEN SUM(s.characters_read) * 60.0
                           / SUM(CASE WHEN s.characters_read > 0 THEN s.duration_seconds ELSE 0 END)
                      ELSE 0.0
                    END AS reading_speed
             FROM reading_sessions s
             JOIN books b ON b.id = s.book_id AND b.deleted_at IS NULL
             GROUP BY b.source_format
             ORDER BY seconds DESC",
        )
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| FormatReadingStat {
                format: row.format,
                seconds: row.seconds,
                characters: row.characters,
                pages: row.pages,
                sessions: row.sessions,
                reading_speed: row.reading_speed,
            })
            .collect())
    }

    pub async fn recent_books(&self, limit: i64) -> Result<Vec<RecentReading>, AppError> {
        let rows = sqlx::query_as::<_, RecentRow>(
            "SELECT rp.book_id, b.title, rp.progress_percent, rp.last_read_at
             FROM reading_progress rp
             JOIN books b ON b.id = rp.book_id AND b.deleted_at IS NULL
             ORDER BY rp.last_read_at DESC
             LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| RecentReading {
                book_id: row.book_id,
                title: row.title,
                progress_percent: row.progress_percent,
                last_read_at: row.last_read_at,
            })
            .collect())
    }
}
