-- 0022_character_appearances.sql
-- 角色出场记录：按角色 × 章节保存扫描结果，重新扫描时整部作品覆盖。

CREATE TABLE IF NOT EXISTS character_appearances (
    character_id     TEXT NOT NULL REFERENCES writer_characters(id) ON DELETE CASCADE,
    document_id      TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    work_id          TEXT NOT NULL REFERENCES writer_works(id) ON DELETE CASCADE,
    occurrence_count INTEGER NOT NULL DEFAULT 0,
    first_offset     INTEGER,
    updated_at       TEXT NOT NULL,
    PRIMARY KEY (character_id, document_id)
);

CREATE INDEX IF NOT EXISTS idx_character_appearances_work
    ON character_appearances (work_id, character_id);

CREATE INDEX IF NOT EXISTS idx_character_appearances_document
    ON character_appearances (document_id);
