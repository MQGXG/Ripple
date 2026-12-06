-- 0008_reader_notes.sql
-- 阅读笔记：锚定到书籍原文位置的笔记，与知微独立笔记分开。

CREATE TABLE IF NOT EXISTS reader_notes (
    id           TEXT PRIMARY KEY,
    book_id      TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    locator_json TEXT NOT NULL,
    quote        TEXT NOT NULL,
    content      TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE INDEX IF NOT EXISTS idx_reader_notes_book_id
    ON reader_notes (book_id);
