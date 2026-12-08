use std::collections::{BTreeMap, HashSet};

use chrono::{DateTime, Duration, Local, NaiveDate, Timelike, Utc};
use sqlx::SqlitePool;

use crate::domain::stats::{
    DailyReading, HourlyReading, NewReadingSession, ReadingGoal, ReadingStats,
};
use crate::error::AppError;
use crate::infrastructure::database::repositories::reading_stats_repository::ReadingStatsRepository;

const MAX_ID_CHARS: usize = 64;
const MAX_DURATION_SECONDS: i64 = 24 * 60 * 60;
const MAX_CHARACTERS_PER_SESSION: i64 = 10_000_000;
const MAX_PAGES_PER_SESSION: i64 = 100_000;
const STREAK_WINDOW_DAYS: i64 = 400;
const DAILY_WINDOW_DAYS: i64 = 365;
const HOURLY_WINDOW_DAYS: i64 = 30;
const GOAL_PERIODS: [&str; 3] = ["day", "week", "month"];

pub struct RecordReadingSessionInput {
    pub book_id: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
    pub characters_read: i64,
    pub pages_read: i64,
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

        if input.characters_read < 0 || input.characters_read > MAX_CHARACTERS_PER_SESSION {
            return Err(invalid("阅读字数超出允许范围"));
        }

        if input.pages_read < 0 || input.pages_read > MAX_PAGES_PER_SESSION {
            return Err(invalid("阅读页数超出允许范围"));
        }

        repository
            .insert_session(&NewReadingSession {
                book_id: book_id.to_string(),
                started_at: started_at.to_rfc3339(),
                ended_at: ended_at.to_rfc3339(),
                duration_seconds: input.duration_seconds,
                characters_read: input.characters_read,
                pages_read: input.pages_read,
            })
            .await
    }

    pub async fn set_goals(&self, goals: Vec<(String, i64)>) -> Result<Vec<ReadingGoal>, AppError> {
        if goals.is_empty() {
            return Err(invalid("至少需要一个阅读目标"));
        }

        let mut normalized: Vec<ReadingGoal> = Vec::new();

        for (period, target_seconds) in goals {
            let period = period.trim().to_lowercase();

            if !GOAL_PERIODS.contains(&period.as_str()) {
                return Err(invalid("阅读目标周期无效"));
            }

            let max_seconds = match period.as_str() {
                "day" => 24 * 60 * 60,
                "week" => 7 * 24 * 60 * 60,
                _ => 31 * 24 * 60 * 60,
            };

            if target_seconds < 0 || target_seconds > max_seconds {
                return Err(invalid("阅读目标时长超出允许范围"));
            }

            if let Some(existing) = normalized.iter_mut().find(|goal| goal.period == period) {
                existing.target_seconds = target_seconds;
            } else {
                normalized.push(ReadingGoal {
                    period,
                    target_seconds,
                });
            }
        }

        let repository = ReadingStatsRepository::new(self.pool);
        repository
            .set_goals(&normalized, &Utc::now().to_rfc3339())
            .await?;

        repository.goals().await
    }

    pub async fn get(&self) -> Result<ReadingStats, AppError> {
        let repository = ReadingStatsRepository::new(self.pool);
        let now = Local::now();
        let today = now.date_naive();
        let since = (now - Duration::days(STREAK_WINDOW_DAYS)).to_rfc3339();
        let hourly_cutoff = now - Duration::days(HOURLY_WINDOW_DAYS);
        let sessions = repository.sessions_since(&since).await?;
        let totals = repository.totals().await?;
        let counts = repository.content_counts().await?;
        let book_stats = repository.book_stats(50).await?;
        let recent_books = repository.recent_books(5).await?;
        let goals = repository.goals().await?;
        let format_stats = repository.format_stats().await?;

        let mut by_day: BTreeMap<String, i64> = BTreeMap::new();
        let mut by_hour = [0_i64; 24];
        let today_key = today.to_string();
        let month_prefix = today.format("%Y-%m").to_string();
        let mut today_characters = 0;
        let mut speed_characters = 0;
        let mut speed_seconds = 0;
        let mut today_speed_characters = 0;
        let mut today_speed_seconds = 0;

        for session in &sessions {
            let date = local_date(&session.started_at);

            if let Some(date) = date {
                *by_day.entry(date.clone()).or_default() += session.duration_seconds;

                if date == today_key {
                    today_characters += session.characters_read;
                }

                if session.characters_read > 0 {
                    speed_characters += session.characters_read;
                    speed_seconds += session.duration_seconds;

                    if date == today_key {
                        today_speed_characters += session.characters_read;
                        today_speed_seconds += session.duration_seconds;
                    }
                }
            }

            if let Ok(started) = DateTime::parse_from_rfc3339(&session.started_at) {
                if started >= hourly_cutoff {
                    let hour = started.with_timezone(&Local).hour() as usize;
                    by_hour[hour] += session.duration_seconds;
                }
            }
        }

        let today_seconds = by_day.get(&today_key).copied().unwrap_or(0);
        let week_seconds = (0..7)
            .map(|offset| {
                let date = (today - Duration::days(offset)).to_string();
                by_day.get(&date).copied().unwrap_or(0)
            })
            .sum();
        let month_seconds = by_day
            .iter()
            .filter(|(date, _)| date.starts_with(&month_prefix))
            .map(|(_, seconds)| *seconds)
            .sum();
        let active_days = by_day.len() as i64;
        let streak_days = current_streak(&by_day, today);
        let longest_streak_days = longest_streak(&by_day);
        let average_per_active_day_seconds = if active_days > 0 {
            totals.seconds / active_days
        } else {
            0
        };
        let best_day = by_day
            .iter()
            .max_by_key(|(_, seconds)| *seconds)
            .map(|(date, seconds)| DailyReading {
                date: date.clone(),
                seconds: *seconds,
            });
        let daily = (0..DAILY_WINDOW_DAYS)
            .rev()
            .map(|offset| {
                let date = (today - Duration::days(offset)).to_string();
                let seconds = by_day.get(&date).copied().unwrap_or(0);
                DailyReading { date, seconds }
            })
            .collect();

        Ok(ReadingStats {
            total_seconds: totals.seconds,
            today_seconds,
            week_seconds,
            month_seconds,
            active_days,
            streak_days,
            longest_streak_days,
            average_per_active_day_seconds,
            best_day,
            total_characters: totals.characters,
            total_pages: totals.pages,
            reading_speed: speed_per_minute(speed_characters, speed_seconds),
            today_characters,
            today_reading_speed: speed_per_minute(today_speed_characters, today_speed_seconds),
            total_sessions: totals.sessions,
            goals,
            hourly: (0..24)
                .map(|hour| HourlyReading {
                    hour,
                    seconds: by_hour[hour as usize],
                })
                .collect(),
            format_stats,
            counts,
            daily,
            book_stats,
            recent_books,
        })
    }
}

fn speed_per_minute(characters: i64, seconds: i64) -> f64 {
    if characters <= 0 || seconds <= 0 {
        return 0.0;
    }

    characters as f64 / (seconds as f64 / 60.0)
}

pub(crate) fn local_date(value: &str) -> Option<String> {
    DateTime::parse_from_rfc3339(value)
        .ok()
        .map(|date| date.with_timezone(&Local).date_naive().to_string())
}

pub(crate) fn current_streak(by_day: &BTreeMap<String, i64>, today: NaiveDate) -> i64 {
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

pub(crate) fn longest_streak(by_day: &BTreeMap<String, i64>) -> i64 {
    let mut dates: Vec<NaiveDate> = by_day
        .keys()
        .filter_map(|date| NaiveDate::parse_from_str(date, "%Y-%m-%d").ok())
        .collect();

    dates.sort_unstable();
    dates.dedup();

    let mut longest = 0;
    let mut current = 0;
    let mut previous: Option<NaiveDate> = None;

    for date in dates {
        current = match previous {
            Some(previous) if date == previous + Duration::days(1) => current + 1,
            _ => 1,
        };
        longest = longest.max(current);
        previous = Some(date);
    }

    longest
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
            characters_read: 0,
            pages_read: 0,
        }
    }

    #[tokio::test]
    async fn records_sessions_and_aggregates_totals() {
        let pool = test_pool().await;
        let service = ReadingStatsService::new(&pool);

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

        let mut first = input(&first_start, &first_end, 600);
        first.characters_read = 6_000;
        first.pages_read = 4;
        service.record(first).await.expect("first");
        service
            .record(input(&second_start, &second_end, 300))
            .await
            .expect("second");

        let stats = service.get().await.expect("stats");
        assert_eq!(stats.total_seconds, 900);
        assert_eq!(stats.total_characters, 6_000);
        assert_eq!(stats.total_pages, 4);
        assert_eq!(stats.total_sessions, 2);
        assert_eq!(stats.counts.books, 1);
        assert!(stats.today_seconds + stats.week_seconds >= 900);
        assert_eq!(stats.book_stats.len(), 1);
        assert_eq!(stats.book_stats[0].seconds, 900);
        assert_eq!(stats.book_stats[0].sessions, 2);
        assert_eq!(stats.book_stats[0].characters, 6_000);
        assert_eq!(stats.book_stats[0].pages, 4);
        assert_eq!(stats.daily.len(), 365);
        assert_eq!(stats.reading_speed, 600.0);
        assert_eq!(stats.today_reading_speed, 600.0);
        assert!(stats.longest_streak_days >= 1);
        assert!(stats.best_day.is_some());
        assert_eq!(stats.hourly.len(), 24);
        assert_eq!(
            stats.hourly.iter().map(|hour| hour.seconds).sum::<i64>(),
            900
        );
        assert_eq!(stats.format_stats.len(), 1);
        assert_eq!(stats.format_stats[0].format, "txt");
        assert_eq!(stats.format_stats[0].reading_speed, 600.0);
        assert!(stats.month_seconds >= 900);
    }

    #[tokio::test]
    async fn sets_and_reads_reading_goals() {
        let pool = test_pool().await;
        let service = ReadingStatsService::new(&pool);

        let goals = service
            .set_goals(vec![
                ("day".to_string(), 1800),
                ("week".to_string(), 7200),
                ("month".to_string(), 0),
            ])
            .await
            .expect("set goals");
        assert_eq!(goals.len(), 3);
        assert!(goals
            .iter()
            .any(|goal| goal.period == "day" && goal.target_seconds == 1800));
        assert!(goals
            .iter()
            .any(|goal| goal.period == "month" && goal.target_seconds == 0));

        let stats = service.get().await.expect("stats");
        assert_eq!(stats.goals.len(), 3);

        let error = service
            .set_goals(vec![("year".to_string(), 3600)])
            .await
            .expect_err("invalid period");
        assert_eq!(error.code(), "READING_STATS_INVALID_INPUT");

        let error = service
            .set_goals(vec![("day".to_string(), 25 * 60 * 60)])
            .await
            .expect_err("too long");
        assert_eq!(error.code(), "READING_STATS_INVALID_INPUT");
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

        let mut negative = input(
            "2026-12-06T01:00:00+00:00",
            "2026-12-06T01:10:00+00:00",
            600,
        );
        negative.characters_read = -1;
        let error = service.record(negative).await.expect_err("negative chars");
        assert_eq!(error.code(), "READING_STATS_INVALID_INPUT");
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
    async fn computes_current_and_longest_streak() {
        let today = Local::now().date_naive();
        let mut by_day = BTreeMap::new();

        for offset in 0..3 {
            by_day.insert((today - Duration::days(offset)).to_string(), 60);
        }

        assert_eq!(current_streak(&by_day, today), 3);
        assert_eq!(longest_streak(&by_day), 3);

        let mut yesterday_only = BTreeMap::new();
        yesterday_only.insert((today - Duration::days(1)).to_string(), 60);
        yesterday_only.insert((today - Duration::days(3)).to_string(), 60);
        assert_eq!(current_streak(&yesterday_only, today), 1);
        assert_eq!(longest_streak(&yesterday_only), 1);
    }
}
