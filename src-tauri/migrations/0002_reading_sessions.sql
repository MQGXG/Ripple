-- 0002_reading_sessions.sql
-- 阅读时长按会话记录，便于统计今日、本周、连续阅读与书籍排行。

CREATE TABLE IF NOT EXISTS reading_sessions (
    id               TEXT PRIMARY KEY,
    book_id          TEXT NOT NULL,
    started_at       TEXT NOT NULL,
    ended_at         TEXT NOT NULL,
    duration_seconds INTEGER NOT NULL,
    created_at       TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_reading_sessions_started_at
    ON reading_sessions (started_at);

CREATE INDEX IF NOT EXISTS idx_reading_sessions_book_id
    ON reading_sessions (book_id);
