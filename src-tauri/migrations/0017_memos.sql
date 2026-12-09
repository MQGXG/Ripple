-- 0017_memos.sql
-- 备忘录：独立于作品与章节的短文本记录，支持软删除进入回收站。
-- 备忘录不参与作品字数与章节统计，也不与 documents 共用表。
CREATE TABLE IF NOT EXISTS memos (
    id           TEXT PRIMARY KEY,
    title        TEXT NOT NULL DEFAULT '',
    content_json TEXT NOT NULL,
    content_text TEXT NOT NULL DEFAULT '',
    word_count   INTEGER NOT NULL DEFAULT 0,
    revision     INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE INDEX IF NOT EXISTS idx_memos_updated_at
    ON memos (updated_at DESC);

CREATE INDEX IF NOT EXISTS idx_memos_deleted_at
    ON memos (deleted_at);
