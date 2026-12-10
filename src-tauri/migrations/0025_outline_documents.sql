-- 0025_outline_documents.sql
-- 大纲以普通文档承载，用 outline_kind 区分分类；NULL 表示普通章节。
-- 分类枚举：work（作品大纲）/ volume（分卷大纲）/ chapter（章节大纲）/ idea（灵感记录）/ other（其他大纲）。
-- 「角色设定」不写分类，由 writer_characters.profile_document_id 自动聚合。
-- 旧文档全部保持 NULL，行为不变。

ALTER TABLE documents ADD COLUMN outline_kind TEXT
    CHECK (outline_kind IS NULL OR outline_kind IN ('work', 'volume', 'chapter', 'idea', 'other'));

CREATE INDEX IF NOT EXISTS idx_documents_outline
    ON documents (work_id, updated_at)
    WHERE outline_kind IS NOT NULL;
