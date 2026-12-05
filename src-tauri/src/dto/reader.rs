use serde::{Deserialize, Serialize};

use crate::domain::reading::ReadingProgress;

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
