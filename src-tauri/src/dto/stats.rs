use serde::{Deserialize, Serialize};

use crate::domain::stats::{ReadingStats, WritingStats};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordReadingSessionInputDto {
    pub book_id: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
    #[serde(default)]
    pub characters_read: i64,
    #[serde(default)]
    pub pages_read: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingGoalInputDto {
    pub period: String,
    pub target_seconds: i64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetReadingGoalsInputDto {
    pub goals: Vec<ReadingGoalInputDto>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyReadingDto {
    pub date: String,
    pub seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookReadingStatDto {
    pub book_id: String,
    pub title: String,
    pub seconds: i64,
    pub sessions: i64,
    pub characters: i64,
    pub pages: i64,
    pub progress_percent: f64,
    pub last_read_at: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ContentCountsDto {
    pub books: i64,
    pub books_started: i64,
    pub books_finished: i64,
    pub excerpts: i64,
    pub notes: i64,
    pub tags: i64,
    pub highlights: i64,
    pub bookmarks: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentReadingDto {
    pub book_id: String,
    pub title: String,
    pub progress_percent: f64,
    pub last_read_at: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingGoalDto {
    pub period: String,
    pub target_seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HourlyReadingDto {
    pub hour: i32,
    pub seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FormatReadingStatDto {
    pub format: String,
    pub seconds: i64,
    pub characters: i64,
    pub pages: i64,
    pub sessions: i64,
    pub reading_speed: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingStatsDto {
    pub total_seconds: i64,
    pub today_seconds: i64,
    pub week_seconds: i64,
    pub month_seconds: i64,
    pub active_days: i64,
    pub streak_days: i64,
    pub longest_streak_days: i64,
    pub average_per_active_day_seconds: i64,
    pub best_day: Option<DailyReadingDto>,
    pub total_characters: i64,
    pub total_pages: i64,
    pub reading_speed: f64,
    pub today_characters: i64,
    pub today_reading_speed: f64,
    pub total_sessions: i64,
    pub goals: Vec<ReadingGoalDto>,
    pub hourly: Vec<HourlyReadingDto>,
    pub format_stats: Vec<FormatReadingStatDto>,
    pub counts: ContentCountsDto,
    pub daily: Vec<DailyReadingDto>,
    pub book_stats: Vec<BookReadingStatDto>,
    pub recent_books: Vec<RecentReadingDto>,
}

impl From<ReadingStats> for ReadingStatsDto {
    fn from(stats: ReadingStats) -> Self {
        Self {
            total_seconds: stats.total_seconds,
            today_seconds: stats.today_seconds,
            week_seconds: stats.week_seconds,
            month_seconds: stats.month_seconds,
            active_days: stats.active_days,
            streak_days: stats.streak_days,
            longest_streak_days: stats.longest_streak_days,
            average_per_active_day_seconds: stats.average_per_active_day_seconds,
            best_day: stats.best_day.map(|item| DailyReadingDto {
                date: item.date,
                seconds: item.seconds,
            }),
            total_characters: stats.total_characters,
            total_pages: stats.total_pages,
            reading_speed: stats.reading_speed,
            today_characters: stats.today_characters,
            today_reading_speed: stats.today_reading_speed,
            total_sessions: stats.total_sessions,
            goals: stats
                .goals
                .into_iter()
                .map(|goal| ReadingGoalDto {
                    period: goal.period,
                    target_seconds: goal.target_seconds,
                })
                .collect(),
            hourly: stats
                .hourly
                .into_iter()
                .map(|item| HourlyReadingDto {
                    hour: item.hour,
                    seconds: item.seconds,
                })
                .collect(),
            format_stats: stats
                .format_stats
                .into_iter()
                .map(|item| FormatReadingStatDto {
                    format: item.format,
                    seconds: item.seconds,
                    characters: item.characters,
                    pages: item.pages,
                    sessions: item.sessions,
                    reading_speed: item.reading_speed,
                })
                .collect(),
            counts: ContentCountsDto {
                books: stats.counts.books,
                books_started: stats.counts.books_started,
                books_finished: stats.counts.books_finished,
                excerpts: stats.counts.excerpts,
                notes: stats.counts.notes,
                tags: stats.counts.tags,
                highlights: stats.counts.highlights,
                bookmarks: stats.counts.bookmarks,
            },
            daily: stats
                .daily
                .into_iter()
                .map(|item| DailyReadingDto {
                    date: item.date,
                    seconds: item.seconds,
                })
                .collect(),
            book_stats: stats
                .book_stats
                .into_iter()
                .map(|item| BookReadingStatDto {
                    book_id: item.book_id,
                    title: item.title,
                    seconds: item.seconds,
                    sessions: item.sessions,
                    characters: item.characters,
                    pages: item.pages,
                    progress_percent: item.progress_percent,
                    last_read_at: item.last_read_at,
                })
                .collect(),
            recent_books: stats
                .recent_books
                .into_iter()
                .map(|item| RecentReadingDto {
                    book_id: item.book_id,
                    title: item.title,
                    progress_percent: item.progress_percent,
                    last_read_at: item.last_read_at,
                })
                .collect(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordWritingSessionInputDto {
    pub document_id: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
    pub characters_written: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DailyWritingDto {
    pub date: String,
    pub characters: i64,
    pub seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HourlyWritingDto {
    pub hour: i32,
    pub characters: i64,
    pub seconds: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkWritingStatDto {
    pub work_id: String,
    pub title: String,
    pub word_count: i64,
    pub characters: i64,
    pub seconds: i64,
    pub sessions: i64,
    pub last_written_at: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WritingStatsDto {
    pub total_seconds: i64,
    pub today_seconds: i64,
    pub week_seconds: i64,
    pub month_seconds: i64,
    pub total_characters: i64,
    pub today_characters: i64,
    pub week_characters: i64,
    pub month_characters: i64,
    pub active_days: i64,
    pub streak_days: i64,
    pub longest_streak_days: i64,
    pub average_per_active_day_characters: i64,
    pub best_day: Option<DailyWritingDto>,
    pub writing_speed: f64,
    pub today_writing_speed: f64,
    pub total_sessions: i64,
    pub current_words: i64,
    pub hourly: Vec<HourlyWritingDto>,
    pub daily: Vec<DailyWritingDto>,
    pub work_stats: Vec<WorkWritingStatDto>,
}

impl From<WritingStats> for WritingStatsDto {
    fn from(stats: WritingStats) -> Self {
        Self {
            total_seconds: stats.total_seconds,
            today_seconds: stats.today_seconds,
            week_seconds: stats.week_seconds,
            month_seconds: stats.month_seconds,
            total_characters: stats.total_characters,
            today_characters: stats.today_characters,
            week_characters: stats.week_characters,
            month_characters: stats.month_characters,
            active_days: stats.active_days,
            streak_days: stats.streak_days,
            longest_streak_days: stats.longest_streak_days,
            average_per_active_day_characters: stats.average_per_active_day_characters,
            best_day: stats.best_day.map(|day| DailyWritingDto {
                date: day.date,
                characters: day.characters,
                seconds: day.seconds,
            }),
            writing_speed: stats.writing_speed,
            today_writing_speed: stats.today_writing_speed,
            total_sessions: stats.total_sessions,
            current_words: stats.current_words,
            hourly: stats
                .hourly
                .into_iter()
                .map(|item| HourlyWritingDto {
                    hour: item.hour,
                    characters: item.characters,
                    seconds: item.seconds,
                })
                .collect(),
            daily: stats
                .daily
                .into_iter()
                .map(|item| DailyWritingDto {
                    date: item.date,
                    characters: item.characters,
                    seconds: item.seconds,
                })
                .collect(),
            work_stats: stats
                .work_stats
                .into_iter()
                .map(|item| WorkWritingStatDto {
                    work_id: item.work_id,
                    title: item.title,
                    word_count: item.word_count,
                    characters: item.characters,
                    seconds: item.seconds,
                    sessions: item.sessions,
                    last_written_at: item.last_written_at,
                })
                .collect(),
        }
    }
}
