use serde::{Deserialize, Serialize};

use crate::domain::reading::{ReadingProgress, RecentBook};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReadingProgressDto {
    pub book_id: String,
    pub locator_json: String,
    pub progress_percent: f64,
    pub last_read_at: String,
    pub updated_at: String,
}

impl From<ReadingProgress> for ReadingProgressDto {
    fn from(progress: ReadingProgress) -> Self {
        Self {
            book_id: progress.book_id,
            locator_json: progress.locator_json,
            progress_percent: progress.progress_percent,
            last_read_at: progress.last_read_at,
            updated_at: progress.updated_at,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveProgressInputDto {
    pub book_id: String,
    pub locator_json: String,
    pub progress_percent: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentBookDto {
    pub book_id: String,
    pub title: String,
    pub format: String,
    pub progress_percent: f64,
    pub last_read_at: String,
}

impl From<RecentBook> for RecentBookDto {
    fn from(book: RecentBook) -> Self {
        Self {
            book_id: book.book_id,
            title: book.title,
            format: book.source_format,
            progress_percent: book.progress_percent,
            last_read_at: book.last_read_at,
        }
    }
}
