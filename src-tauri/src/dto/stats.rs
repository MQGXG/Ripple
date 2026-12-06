use serde::{Deserialize, Serialize};

use crate::domain::stats::ReadingStats;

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
pub struct ReadingStatsDto {
    pub total_seconds: i64,
    pub today_seconds: i64,
    pub week_seconds: i64,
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
