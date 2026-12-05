#[derive(Debug, Clone)]
pub struct ReadingProgress {
    pub id: String,
    pub book_id: String,
    pub locator_json: String,
    pub progress_percent: f64,
    pub last_read_at: String,
    pub updated_at: String,
}
