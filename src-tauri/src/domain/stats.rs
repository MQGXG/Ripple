#[derive(Debug, Clone)]
pub struct NewReadingSession {
    pub book_id: String,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
    pub characters_read: i64,
    pub pages_read: i64,
}

#[derive(Debug, Clone)]
pub struct ReadingSessionRow {
    pub started_at: String,
    pub duration_seconds: i64,
    pub characters_read: i64,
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
    pub sessions: i64,
    pub characters: i64,
    pub pages: i64,
    pub progress_percent: f64,
    pub last_read_at: Option<String>,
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
pub struct ReadingTotals {
    pub seconds: i64,
    pub characters: i64,
    pub pages: i64,
    pub sessions: i64,
}

#[derive(Debug, Clone)]
pub struct ReadingGoal {
    pub period: String,
    pub target_seconds: i64,
}

#[derive(Debug, Clone)]
pub struct HourlyReading {
    pub hour: i32,
    pub seconds: i64,
}

#[derive(Debug, Clone)]
pub struct FormatReadingStat {
    pub format: String,
    pub seconds: i64,
    pub characters: i64,
    pub pages: i64,
    pub sessions: i64,
    pub reading_speed: f64,
}

#[derive(Debug, Clone)]
pub struct ReadingStats {
    pub total_seconds: i64,
    pub today_seconds: i64,
    pub week_seconds: i64,
    pub month_seconds: i64,
    pub active_days: i64,
    pub streak_days: i64,
    pub longest_streak_days: i64,
    pub average_per_active_day_seconds: i64,
    pub best_day: Option<DailyReading>,
    pub total_characters: i64,
    pub total_pages: i64,
    pub reading_speed: f64,
    pub today_characters: i64,
    pub today_reading_speed: f64,
    pub total_sessions: i64,
    pub goals: Vec<ReadingGoal>,
    pub hourly: Vec<HourlyReading>,
    pub format_stats: Vec<FormatReadingStat>,
    pub counts: ContentCounts,
    pub daily: Vec<DailyReading>,
    pub book_stats: Vec<BookReadingStat>,
    pub recent_books: Vec<RecentReading>,
}

#[derive(Debug, Clone)]
pub struct NewWritingSession {
    pub document_id: String,
    pub work_id: Option<String>,
    pub started_at: String,
    pub ended_at: String,
    pub duration_seconds: i64,
    pub characters_written: i64,
}

#[derive(Debug, Clone)]
pub struct WritingSessionRow {
    pub started_at: String,
    pub duration_seconds: i64,
    pub characters_written: i64,
}

#[derive(Debug, Clone)]
pub struct DailyWriting {
    pub date: String,
    pub characters: i64,
    pub seconds: i64,
}

#[derive(Debug, Clone)]
pub struct HourlyWriting {
    pub hour: i32,
    pub characters: i64,
    pub seconds: i64,
}

#[derive(Debug, Clone)]
pub struct WorkWritingStat {
    pub work_id: String,
    pub title: String,
    pub word_count: i64,
    pub characters: i64,
    pub seconds: i64,
    pub sessions: i64,
    pub last_written_at: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct WritingTotals {
    pub seconds: i64,
    pub characters: i64,
    pub sessions: i64,
}

#[derive(Debug, Clone)]
pub struct WritingStats {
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
    pub best_day: Option<DailyWriting>,
    pub writing_speed: f64,
    pub today_writing_speed: f64,
    pub total_sessions: i64,
    pub current_words: i64,
    pub hourly: Vec<HourlyWriting>,
    pub daily: Vec<DailyWriting>,
    pub work_stats: Vec<WorkWritingStat>,
}
