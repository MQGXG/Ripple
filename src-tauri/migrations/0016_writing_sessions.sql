-- 0016_writing_sessions.sql
-- 码字会话：写作页按可见编辑时间与新增字数累计，定时或离开编辑器时写入。
-- 只记录编辑器内实际新增字数；删除内容不计入，隐藏窗口与长时间无输入不计时长。
CREATE TABLE IF NOT EXISTS writing_sessions (
    id                 TEXT PRIMARY KEY,
    document_id        TEXT REFERENCES documents(id) ON DELETE SET NULL,
    work_id            TEXT REFERENCES writer_works(id) ON DELETE SET NULL,
    started_at         TEXT NOT NULL,
    ended_at           TEXT NOT NULL,
    duration_seconds   INTEGER NOT NULL,
    characters_written INTEGER NOT NULL DEFAULT 0,
    created_at         TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_writing_sessions_started_at
    ON writing_sessions (started_at);

CREATE INDEX IF NOT EXISTS idx_writing_sessions_work_id
    ON writing_sessions (work_id);
