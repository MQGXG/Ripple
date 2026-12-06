use serde::{Deserialize, Serialize};

use crate::domain::stats::ReadingStats;

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordReadingSessionInputDto {
    pub book_id: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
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
    pub counts: ContentCountsDto,
    pub daily: Vec<DailyReadingDto>,
    pub top_books: Vec<BookReadingStatDto>,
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
            top_books: stats
                .top_books
                .into_iter()
                .map(|item| BookReadingStatDto {
                    book_id: item.book_id,
                    title: item.title,
                    seconds: item.seconds,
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
