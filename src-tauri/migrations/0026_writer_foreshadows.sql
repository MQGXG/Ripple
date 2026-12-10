-- 0026_writer_foreshadows.sql
-- 伏笔按作品独立建模：状态流转 + 埋下 / 回收两个正文位置锚点。
-- 状态枚举：unplanted（待埋下）/ planted（待回收）/ recovered（已回收）。
-- 位置锚点存 JSON：{ documentId, documentTitle, from, to, text }；未记录时为空。

CREATE TABLE IF NOT EXISTS writer_foreshadows (
    id                     TEXT PRIMARY KEY,
    work_id                TEXT NOT NULL REFERENCES writer_works(id) ON DELETE CASCADE,
    title                  TEXT NOT NULL,
    description            TEXT NOT NULL DEFAULT '',
    status                 TEXT NOT NULL DEFAULT 'unplanted'
        CHECK (status IN ('unplanted', 'planted', 'recovered')),
    planted_locator_json   TEXT,
    recovered_locator_json TEXT,
    sort_order             INTEGER NOT NULL DEFAULT 0,
    revision               INTEGER NOT NULL DEFAULT 0,
    created_at             TEXT NOT NULL,
    updated_at             TEXT NOT NULL,
    deleted_at             TEXT
);

CREATE INDEX IF NOT EXISTS idx_writer_foreshadows_work_sort
    ON writer_foreshadows (work_id, sort_order)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_writer_foreshadows_work_status
    ON writer_foreshadows (work_id, status)
    WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_writer_foreshadows_work_deleted
    ON writer_foreshadows (work_id, deleted_at)
    WHERE deleted_at IS NOT NULL;
