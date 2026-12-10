-- 0024_character_relation_labels.sql
-- 角色关系从单一标签升级为双向称谓：
-- from_label 表示 from_character 对 to_character 的称谓，to_label 表示反向称谓。
-- 旧数据把原 label 视为 from -> to 的称谓，反向留空，避免凭空编造称呼。

ALTER TABLE character_relations RENAME TO character_relations_legacy;

CREATE TABLE character_relations (
    id                TEXT PRIMARY KEY,
    work_id           TEXT NOT NULL REFERENCES writer_works(id) ON DELETE CASCADE,
    from_character_id TEXT NOT NULL REFERENCES writer_characters(id) ON DELETE CASCADE,
    to_character_id   TEXT NOT NULL REFERENCES writer_characters(id) ON DELETE CASCADE,
    from_label        TEXT NOT NULL,
    to_label          TEXT NOT NULL DEFAULT '',
    description       TEXT NOT NULL DEFAULT '',
    sort_order        INTEGER NOT NULL DEFAULT 0,
    created_at        TEXT NOT NULL,
    updated_at        TEXT NOT NULL,
    CHECK (from_character_id <> to_character_id)
);

INSERT INTO character_relations
    (id, work_id, from_character_id, to_character_id, from_label, to_label,
     description, sort_order, created_at, updated_at)
SELECT id, work_id, from_character_id, to_character_id, label, '',
       description, sort_order, created_at, updated_at
FROM character_relations_legacy;

DROP TABLE character_relations_legacy;

CREATE UNIQUE INDEX IF NOT EXISTS idx_character_relations_pair
    ON character_relations (work_id, from_character_id, to_character_id);

CREATE INDEX IF NOT EXISTS idx_character_relations_work
    ON character_relations (work_id, sort_order, created_at);
