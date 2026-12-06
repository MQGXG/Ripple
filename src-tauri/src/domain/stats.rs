#[derive(Debug, Clone)]
pub struct NewReadingSession {
    pub book_id: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
}

#[derive(Debug, Clone)]
pub struct ReadingSessionRow {
    pub started_at: String,
    pub duration_seconds: i64,
}

#[derive(Debug, Clone)]
pub struct DailyReading {
    pub date: String,
    pub seconds: i64,
}

#[derive(Debug, Clone)]
pub struct BookReadingStat {
    pub book_id: String,
    pub title: String,
    pub seconds: i64,
}

#[derive(Debug, Clone, Default)]
pub struct ContentCounts {
    pub books: i64,
    pub books_started: i64,
    pub books_finished: i64,
    pub excerpts: i64,
    pub notes: i64,
    pub tags: i64,
    pub highlights: i64,
    pub bookmarks: i64,
}

#[derive(Debug, Clone)]
pub struct RecentReading {
    pub book_id: String,
    pub title: String,
    pub progress_percent: f64,
    pub last_read_at: String,
}

#[derive(Debug, Clone)]
pub struct ReadingStats {
    pub total_seconds: i64,
    pub today_seconds: i64,
    pub week_seconds: i64,
    pub active_days: i64,
    pub streak_days: i64,
    pub counts: ContentCounts,
    pub daily: Vec<DailyReading>,
    pub top_books: Vec<BookReadingStat>,
    pub recent_books: Vec<RecentReading>,
}
