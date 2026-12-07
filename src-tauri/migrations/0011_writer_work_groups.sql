-- 码字台增强：作品分组、隐藏与批量操作的基础字段。

CREATE TABLE IF NOT EXISTS writer_work_groups (
    id          TEXT PRIMARY KEY,
    name        TEXT NOT NULL,
    order_index INTEGER NOT NULL DEFAULT 0,
    hidden_at   TEXT,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_writer_work_groups_hidden
    ON writer_work_groups (hidden_at);

ALTER TABLE writer_works
    ADD COLUMN group_id TEXT REFERENCES writer_work_groups(id) ON DELETE SET NULL;

ALTER TABLE writer_works
    ADD COLUMN hidden_at TEXT;

CREATE INDEX IF NOT EXISTS idx_writer_works_group_id
    ON writer_works (group_id);

CREATE INDEX IF NOT EXISTS idx_writer_works_hidden
    ON writer_works (hidden_at);
