use std::collections::{BTreeMap, HashSet};

use chrono::{DateTime, Duration, Local};
use sqlx::SqlitePool;

use crate::domain::stats::{DailyReading, NewReadingSession, ReadingStats};
use crate::error::AppError;
use crate::infrastructure::database::repositories::reading_stats_repository::ReadingStatsRepository;

const MAX_ID_CHARS: usize = 64;
const MAX_DURATION_SECONDS: i64 = 24 * 60 * 60;
const STREAK_WINDOW_DAYS: i64 = 400;

pub struct RecordReadingSessionInput {
    pub book_id: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
}

pub struct ReadingStatsService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ReadingStatsService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn record(&self, input: RecordReadingSessionInput) -> Result<(), AppError> {
        let book_id = input.book_id.trim();

        if book_id.is_empty() || book_id.chars().count() > MAX_ID_CHARS {
            return Err(invalid("书籍 ID 无效"));
        }

        let repository = ReadingStatsRepository::new(self.pool);

        if !repository.book_exists(book_id).await? {
            return Err(AppError::business("BOOK_NOT_FOUND", "书籍不存在或已删除"));
        }

        let started_at = DateTime::parse_from_rfc3339(input.started_at.trim())
            .map_err(|_| invalid("阅读开始时间格式无效"))?;
        let ended_at = DateTime::parse_from_rfc3339(input.ended_at.trim())
            .map_err(|_| invalid("阅读结束时间格式无效"))?;

        if ended_at < started_at {
            return Err(invalid("阅读结束时间不能早于开始时间"));
        }

        if input.duration_seconds <= 0 || input.duration_seconds > MAX_DURATION_SECONDS {
            return Err(invalid("阅读时长超出允许范围"));
        }

        let span = (ended_at - started_at).num_seconds();

        if input.duration_seconds > span + 60 {
            return Err(invalid("阅读时长与时间区间不一致"));
        }

        repository
            .insert_session(&NewReadingSession {
                book_id: book_id.to_string(),
                started_at: started_at.to_rfc3339(),
                ended_at: ended_at.to_rfc3339(),
                duration_seconds: input.duration_seconds,
            })
            .await
    }

    pub async fn get(&self) -> Result<ReadingStats, AppError> {
        let repository = ReadingStatsRepository::new(self.pool);
        let now = Local::now();
        let today = now.date_naive();
        let since = (now - Duration::days(STREAK_WINDOW_DAYS)).to_rfc3339();
        let sessions = repository.sessions_since(&since).await?;
        let total_seconds = repository.total_seconds().await?;
        let counts = repository.content_counts().await?;
        let top_books = repository.top_books(5).await?;
        let recent_books = repository.recent_books(5).await?;

        let mut by_day: BTreeMap<String, i64> = BTreeMap::new();

        for session in &sessions {
            let date = local_date(&session.started_at);

            if let Some(date) = date {
                *by_day.entry(date).or_default() += session.duration_seconds;
            }
        }

        let today_key = today.to_string();
        let today_seconds = by_day.get(&today_key).copied().unwrap_or(0);
        let week_seconds = (0..7)
            .map(|offset| {
                let date = (today - Duration::days(offset)).to_string();
                by_day.get(&date).copied().unwrap_or(0)
            })
            .sum();
        let active_days = by_day.len() as i64;
        let streak_days = current_streak(&by_day, today);
        let daily = (0..7)
            .rev()
            .map(|offset| {
                let date = (today - Duration::days(offset)).to_string();
                let seconds = by_day.get(&date).copied().unwrap_or(0);
                DailyReading { date, seconds }
            })
            .collect();

        Ok(ReadingStats {
            total_seconds,
            today_seconds,
            week_seconds,
            active_days,
            streak_days,
            counts,
            daily,
            top_books,
            recent_books,
        })
    }
}

fn local_date(value: &str) -> Option<String> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|date| date.with_timezone(&Local).date_naive().to_string())
}

fn current_streak(by_day: &BTreeMap<String, i64>, today: chrono::NaiveDate) -> i64 {
    let active: HashSet<&str> = by_day.keys().map(String::as_str).collect();
    let mut cursor = if active.contains(today.to_string().as_str()) {
        today
    } else {
        today - Duration::days(1)
    };
    let mut streak = 0;

    while active.contains(cursor.to_string().as_str()) {
        streak += 1;
        cursor -= Duration::days(1);
    }

    streak
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("READING_STATS_INVALID_INPUT", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memory database");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations");

        sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES ('book-1', '观澜', '[]', 'txt', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");

        pool
    }

    fn input(started_at: &str, ended_at: &str, seconds: i64) -> RecordReadingSessionInput {
        RecordReadingSessionInput {
            book_id: "book-1".to_string(),
            started_at: started_at.to_string(),
            ended_at: ended_at.to_string(),
            duration_seconds: seconds,
        }
    }

    #[tokio::test]
    async fn records_sessions_and_aggregates_totals() {
        let pool = test_pool().await;
        let service = ReadingStatsService::new(&pool);

        service
            .record(input(
                "2026-12-06T01:00:00+00:00",
                "2026-12-06T01:10:00+00:00",
                600,
            ))
            .await
            .expect("first");
        service
            .record(input(
                "2026-12-06T02:00:00+00:00",
                "2026-12-06T02:05:00+00:00",
                300,
            ))
            .await
            .expect("second");

        let stats = service.get().await.expect("stats");
        assert_eq!(stats.total_seconds, 900);
        assert_eq!(stats.counts.books, 1);
        assert!(stats.today_seconds + stats.week_seconds >= 900);
        assert_eq!(stats.top_books.len(), 1);
        assert_eq!(stats.top_books[0].seconds, 900);
        assert_eq!(stats.daily.len(), 7);
    }

    #[tokio::test]
    async fn rejects_invalid_sessions() {
        let pool = test_pool().await;
        let service = ReadingStatsService::new(&pool);

        let error = service
            .record(input(
                "2026-12-06T01:00:00+00:00",
                "2026-12-06T01:10:00+00:00",
                0,
            ))
            .await
            .expect_err("zero duration");
        assert_eq!(error.code(), "READING_STATS_INVALID_INPUT");

        let error = service
            .record(input(
                "2026-12-06T01:10:00+00:00",
                "2026-12-06T01:00:00+00:00",
                60,
            ))
            .await
            .expect_err("reversed");
        assert_eq!(error.code(), "READING_STATS_INVALID_INPUT");

        let mut missing = input(
            "2026-12-06T01:00:00+00:00",
            "2026-12-06T01:10:00+00:00",
            600,
        );
        missing.book_id = "missing".to_string();
        let error = service.record(missing).await.expect_err("missing book");
        assert_eq!(error.code(), "BOOK_NOT_FOUND");
    }

    #[tokio::test]
    async fn ignores_tags_whose_entities_are_missing_or_deleted() {
        let pool = test_pool().await;
        let service = ReadingStatsService::new(&pool);

        sqlx::query(
            "INSERT INTO tags (id, name, color, created_at)
             VALUES ('tag-1', '重点', NULL, '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed tag");
        sqlx::query(
            "INSERT INTO entity_tags (id, tag_id, entity_type, entity_id, created_at)
             VALUES ('et-1', 'tag-1', 'excerpt', 'missing', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed entity tag");

        let stats = service.get().await.expect("stats");
        assert_eq!(stats.counts.tags, 0);
    }

    #[tokio::test]
    async fn computes_streak_from_consecutive_days() {
        let today = Local::now().date_naive();
        let mut by_day = BTreeMap::new();

        for offset in 0..3 {
            by_day.insert((today - Duration::days(offset)).to_string(), 60);
        }

        assert_eq!(current_streak(&by_day, today), 3);

        let mut yesterday_only = BTreeMap::new();
        yesterday_only.insert((today - Duration::days(1)).to_string(), 60);
        assert_eq!(current_streak(&yesterday_only, today), 1);
    }
}
