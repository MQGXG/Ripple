use std::collections::BTreeMap;

use chrono::{DateTime, Duration, Local, Timelike};
use sqlx::SqlitePool;

use crate::application::stats::{current_streak, local_date, longest_streak};
use crate::domain::stats::{DailyWriting, HourlyWriting, NewWritingSession, WritingStats};
use crate::error::AppError;
use crate::infrastructure::database::repositories::writing_stats_repository::WritingStatsRepository;

const MAX_ID_CHARS: usize = 64;
const MAX_DURATION_SECONDS: i64 = 24 * 60 * 60;
const MAX_CHARACTERS_PER_SESSION: i64 = 10_000_000;
const STREAK_WINDOW_DAYS: i64 = 400;
const DAILY_WINDOW_DAYS: i64 = 365;
const HOURLY_WINDOW_DAYS: i64 = 30;

pub struct RecordWritingSessionInput {
    pub document_id: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
    pub characters_written: i64,
}

pub struct WritingStatsService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WritingStatsService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn record(&self, input: RecordWritingSessionInput) -> Result<(), AppError> {
        let document_id = input.document_id.trim();

        if document_id.is_empty() || document_id.chars().count() > MAX_ID_CHARS {
            return Err(invalid("文档 ID 无效"));
        }

        let repository = WritingStatsRepository::new(self.pool);
        let context = repository.document_context(document_id).await?;

        let Some(context) = context else {
            return Err(AppError::business("DOCUMENT_NOT_FOUND", "文档不存在"));
        };

        let started_at = DateTime::parse_from_rfc3339(input.started_at.trim())
            .map_err(|_| invalid("码字开始时间格式无效"))?;
        let ended_at = DateTime::parse_from_rfc3339(input.ended_at.trim())
            .map_err(|_| invalid("码字结束时间格式无效"))?;

        if ended_at < started_at {
            return Err(invalid("码字结束时间不能早于开始时间"));
        }

        if input.duration_seconds <= 0 || input.duration_seconds > MAX_DURATION_SECONDS {
            return Err(invalid("码字时长超出允许范围"));
        }

        let span = (ended_at - started_at).num_seconds();

        if input.duration_seconds > span + 60 {
            return Err(invalid("码字时长与时间区间不一致"));
        }

        if input.characters_written <= 0 || input.characters_written > MAX_CHARACTERS_PER_SESSION {
            return Err(invalid("码字字数超出允许范围"));
        }

        repository
            .insert_session(&NewWritingSession {
                document_id: document_id.to_string(),
                work_id: context.work_id,
                started_at: started_at.to_rfc3339(),
                ended_at: ended_at.to_rfc3339(),
                duration_seconds: input.duration_seconds,
                characters_written: input.characters_written,
            })
            .await
    }

    pub async fn get(&self) -> Result<WritingStats, AppError> {
        let repository = WritingStatsRepository::new(self.pool);
        let now = Local::now();
        let today = now.date_naive();
        let since = (now - Duration::days(STREAK_WINDOW_DAYS)).to_rfc3339();
        let hourly_cutoff = now - Duration::days(HOURLY_WINDOW_DAYS);
        let sessions = repository.sessions_since(&since).await?;
        let totals = repository.totals().await?;
        let current_words = repository.current_words().await?;
        let work_stats = repository.work_stats(50).await?;

        let mut by_day: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        let mut by_hour = [(0_i64, 0_i64); 24];
        let today_key = today.to_string();
        let month_prefix = today.format("%Y-%m").to_string();

        for session in &sessions {
            if let Some(date) = local_date(&session.started_at) {
                let entry = by_day.entry(date).or_insert((0, 0));
                entry.0 += session.characters_written;
                entry.1 += session.duration_seconds;
            }

            if let Ok(started) = DateTime::parse_from_rfc3339(&session.started_at) {
                if started >= hourly_cutoff {
                    let hour = started.with_timezone(&Local).hour() as usize;
                    by_hour[hour].0 += session.characters_written;
                    by_hour[hour].1 += session.duration_seconds;
                }
            }
        }

        let today_characters = by_day.get(&today_key).map(|day| day.0).unwrap_or(0);
        let today_seconds = by_day.get(&today_key).map(|day| day.1).unwrap_or(0);
        let week_characters = (0..7)
            .map(|offset| {
                let date = (today - Duration::days(offset)).to_string();
                by_day.get(&date).map(|day| day.0).unwrap_or(0)
            })
            .sum();
        let week_seconds = (0..7)
            .map(|offset| {
                let date = (today - Duration::days(offset)).to_string();
                by_day.get(&date).map(|day| day.1).unwrap_or(0)
            })
            .sum();
        let month_characters = by_day
            .iter()
            .filter(|(date, _)| date.starts_with(&month_prefix))
            .map(|(_, day)| day.0)
            .sum();
        let month_seconds = by_day
            .iter()
            .filter(|(date, _)| date.starts_with(&month_prefix))
            .map(|(_, day)| day.1)
            .sum();

        let characters_by_day: BTreeMap<String, i64> = by_day
            .iter()
            .map(|(date, day)| (date.clone(), day.0))
            .collect();
        let active_days = by_day.len() as i64;
        let streak_days = current_streak(&characters_by_day, today);
        let longest_streak_days = longest_streak(&characters_by_day);
        let window_characters: i64 = by_day.values().map(|day| day.0).sum();
        let average_per_active_day_characters = if active_days > 0 {
            window_characters / active_days
        } else {
            0
        };
        let best_day = by_day
            .iter()
            .max_by(|(_, left), (_, right)| left.0.cmp(&right.0).then(left.1.cmp(&right.1)))
            .map(|(date, day)| DailyWriting {
                date: date.clone(),
                characters: day.0,
                seconds: day.1,
            });
        let daily = (0..DAILY_WINDOW_DAYS)
            .rev()
            .map(|offset| {
                let date = (today - Duration::days(offset)).to_string();
                let (characters, seconds) = by_day.get(&date).copied().unwrap_or((0, 0));
                DailyWriting {
                    date,
                    characters,
                    seconds,
                }
            })
            .collect();

        Ok(WritingStats {
            total_seconds: totals.seconds,
            today_seconds,
            week_seconds,
            month_seconds,
            total_characters: totals.characters,
            today_characters,
            week_characters,
            month_characters,
            active_days,
            streak_days,
            longest_streak_days,
            average_per_active_day_characters,
            best_day,
            writing_speed: speed_per_hour(totals.characters, totals.seconds),
            today_writing_speed: speed_per_hour(today_characters, today_seconds),
            total_sessions: totals.sessions,
            current_words,
            hourly: by_hour
                .iter()
                .enumerate()
                .map(|(hour, (characters, seconds))| HourlyWriting {
                    hour: hour as i32,
                    characters: *characters,
                    seconds: *seconds,
                })
                .collect(),
            daily,
            work_stats,
        })
    }
}

fn speed_per_hour(characters: i64, seconds: i64) -> f64 {
    if characters <= 0 || seconds <= 0 {
        return 0.0;
    }

    characters as f64 / (seconds as f64 / 3600.0)
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("WRITING_STATS_INVALID_INPUT", message)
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
            "INSERT INTO writer_works (id, title, order_index, created_at, updated_at)
             VALUES ('work-1', '观澜', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed work");

        sqlx::query(
            "INSERT INTO writer_works (id, title, order_index, created_at, updated_at)
             VALUES ('work-2', '无邪', 1, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed empty work");

        sqlx::query(
            "INSERT INTO documents
             (id, work_id, title, content_json, content_text, word_count, revision, created_at, updated_at)
             VALUES ('doc-1', 'work-1', '第一章', '{}', '正文', 100, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed document");

        sqlx::query(
            "INSERT INTO documents
             (id, work_id, title, content_json, content_text, word_count, revision, created_at, updated_at)
             VALUES ('doc-2', 'work-2', '第一章', '{}', '正文', 50, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed second document");

        pool
    }

    fn input(
        document_id: &str,
        started_at: &str,
        ended_at: &str,
        seconds: i64,
        characters: i64,
    ) -> RecordWritingSessionInput {
        RecordWritingSessionInput {
            document_id: document_id.to_string(),
            started_at: started_at.to_string(),
            ended_at: ended_at.to_string(),
            duration_seconds: seconds,
            characters_written: characters,
        }
    }

    #[tokio::test]
    async fn records_sessions_and_aggregates_writing_stats() {
        let pool = test_pool().await;
        let service = WritingStatsService::new(&pool);

        let day_start = Local::now()
            .date_naive()
            .and_hms_opt(1, 0, 0)
            .expect("valid time")
            .and_local_timezone(Local)
            .single()
            .expect("local time");
        let first_start = day_start.to_rfc3339();
        let first_end = (day_start + Duration::minutes(10)).to_rfc3339();
        let second_start = (day_start + Duration::hours(1)).to_rfc3339();
        let second_end = (day_start + Duration::hours(1) + Duration::minutes(5)).to_rfc3339();

        service
            .record(input("doc-1", &first_start, &first_end, 600, 6_000))
            .await
            .expect("first");
        service
            .record(input("doc-1", &second_start, &second_end, 300, 2_000))
            .await
            .expect("second");

        let stats = service.get().await.expect("stats");
        assert_eq!(stats.total_seconds, 900);
        assert_eq!(stats.total_characters, 8_000);
        assert_eq!(stats.total_sessions, 2);
        assert_eq!(stats.today_characters, 8_000);
        assert_eq!(stats.today_seconds, 900);
        assert!(stats.week_characters >= 8_000);
        assert!(stats.month_characters >= 8_000);
        assert_eq!(stats.current_words, 150);
        assert_eq!(stats.daily.len(), 365);
        assert_eq!(stats.hourly.len(), 24);
        assert_eq!(
            stats.hourly.iter().map(|hour| hour.characters).sum::<i64>(),
            8_000
        );
        assert_eq!(stats.writing_speed, 32_000.0);
        assert_eq!(stats.today_writing_speed, 32_000.0);
        assert!(stats.longest_streak_days >= 1);
        assert_eq!(
            stats.best_day.as_ref().map(|day| day.characters),
            Some(8_000)
        );

        assert_eq!(stats.work_stats.len(), 2);
        let work = stats
            .work_stats
            .iter()
            .find(|work| work.work_id == "work-1")
            .expect("work stats");
        assert_eq!(work.word_count, 100);
        assert_eq!(work.characters, 8_000);
        assert_eq!(work.seconds, 900);
        assert_eq!(work.sessions, 2);
        assert!(work.last_written_at.is_some());

        let empty_work = stats
            .work_stats
            .iter()
            .find(|work| work.work_id == "work-2")
            .expect("empty work stats");
        assert_eq!(empty_work.word_count, 50);
        assert_eq!(empty_work.characters, 0);
        assert_eq!(empty_work.sessions, 0);
    }

    #[tokio::test]
    async fn rejects_invalid_writing_sessions() {
        let pool = test_pool().await;
        let service = WritingStatsService::new(&pool);

        let error = service
            .record(input(
                "doc-1",
                "2026-12-06T01:00:00+00:00",
                "2026-12-06T01:10:00+00:00",
                0,
                100,
            ))
            .await
            .expect_err("zero duration");
        assert_eq!(error.code(), "WRITING_STATS_INVALID_INPUT");

        let error = service
            .record(input(
                "doc-1",
                "2026-12-06T01:10:00+00:00",
                "2026-12-06T01:00:00+00:00",
                60,
                100,
            ))
            .await
            .expect_err("reversed");
        assert_eq!(error.code(), "WRITING_STATS_INVALID_INPUT");

        let error = service
            .record(input(
                "doc-1",
                "2026-12-06T01:00:00+00:00",
                "2026-12-06T01:10:00+00:00",
                60,
                0,
            ))
            .await
            .expect_err("no characters");
        assert_eq!(error.code(), "WRITING_STATS_INVALID_INPUT");

        let error = service
            .record(input(
                "doc-1",
                "2026-12-06T01:00:00+00:00",
                "2026-12-06T01:10:00+00:00",
                20 * 24 * 60 * 60,
                100,
            ))
            .await
            .expect_err("too long");
        assert_eq!(error.code(), "WRITING_STATS_INVALID_INPUT");

        let error = service
            .record(input(
                "missing",
                "2026-12-06T01:00:00+00:00",
                "2026-12-06T01:10:00+00:00",
                60,
                100,
            ))
            .await
            .expect_err("missing document");
        assert_eq!(error.code(), "DOCUMENT_NOT_FOUND");
    }
}
