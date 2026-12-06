-- 0003_term_highlights.sql
-- 内容上色：按术语组给正文上色，book_id 为空表示全局。

CREATE TABLE IF NOT EXISTS term_highlights (
    id         TEXT PRIMARY KEY,
    book_id    TEXT REFERENCES books(id) ON DELETE CASCADE,
    color      TEXT NOT NULL,
    terms_json TEXT NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_term_highlights_book_id
    ON term_highlights (book_id);
