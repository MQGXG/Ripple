-- 0019_writer_characters.sql
-- 角色按作品独立建模：分组表 + 角色表，不复用 notes / knowledge_cards。
-- 别名存 JSON 数组，aliases_text 为派生检索文本；简介存 TipTap JSON 与纯文本。

CREATE TABLE IF NOT EXISTS writer_character_groups (
    id         TEXT PRIMARY KEY,
    work_id    TEXT NOT NULL REFERENCES writer_works(id) ON DELETE CASCADE,
    name       TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_writer_character_groups_work_name
    ON writer_character_groups (work_id, name COLLATE NOCASE);

CREATE INDEX IF NOT EXISTS idx_writer_character_groups_work_sort
    ON writer_character_groups (work_id, sort_order);

CREATE TABLE IF NOT EXISTS writer_characters (
    id           TEXT PRIMARY KEY,
    work_id      TEXT NOT NULL REFERENCES writer_works(id) ON DELETE CASCADE,
    group_id     TEXT REFERENCES writer_character_groups(id) ON DELETE SET NULL,
    name         TEXT NOT NULL,
    aliases_json TEXT NOT NULL DEFAULT '[]',
    aliases_text TEXT NOT NULL DEFAULT '',
    intro_json   TEXT NOT NULL DEFAULT '{"type":"doc","content":[]}',
    intro_text   TEXT NOT NULL DEFAULT '',
    sort_order   INTEGER NOT NULL DEFAULT 0,
    revision     INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE INDEX IF NOT EXISTS idx_writer_characters_work_status_sort
    ON writer_characters (work_id, deleted_at, sort_order);

CREATE INDEX IF NOT EXISTS idx_writer_characters_group
    ON writer_characters (group_id);
