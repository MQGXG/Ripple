-- 0023_character_relations.sql
-- 角色关系：无向关系按规范顺序（from < to）去重，关系标签与描述独立存储。
-- 不复用通用 relations 表，避免图布局与描述字段污染横切表。

CREATE TABLE IF NOT EXISTS character_relations (
    id                TEXT PRIMARY KEY,
    work_id           TEXT NOT NULL REFERENCES writer_works(id) ON DELETE CASCADE,
    from_character_id TEXT NOT NULL REFERENCES writer_characters(id) ON DELETE CASCADE,
    to_character_id   TEXT NOT NULL REFERENCES writer_characters(id) ON DELETE CASCADE,
    label             TEXT NOT NULL,
    description       TEXT NOT NULL DEFAULT '',
    sort_order        INTEGER NOT NULL DEFAULT 0,
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL,
    CHECK (from_character_id <> to_character_id)
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_character_relations_pair
    ON character_relations (work_id, from_character_id, to_character_id);

CREATE INDEX IF NOT EXISTS idx_character_relations_work
    ON character_relations (work_id, sort_order, created_at);
