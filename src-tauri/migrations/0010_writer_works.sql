-- 作品层：码字台的作品卡片与章节归属。
-- 旧数据统一归入「我的作品」，避免升级后章节从码字台消失。

CREATE TABLE IF NOT EXISTS writer_works (
    id          TEXT PRIMARY KEY,
    title       TEXT NOT NULL,
    author      TEXT,
    description TEXT,
    cover_path  TEXT,
    order_index INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL,
    deleted_at  TEXT
);

CREATE INDEX IF NOT EXISTS idx_writer_works_deleted
    ON writer_works (deleted_at);

ALTER TABLE document_folders
    ADD COLUMN work_id TEXT REFERENCES writer_works(id) ON DELETE SET NULL;

ALTER TABLE documents
    ADD COLUMN work_id TEXT REFERENCES writer_works(id) ON DELETE SET NULL;

INSERT INTO writer_works
    (id, title, author, description, cover_path, order_index, created_at, updated_at, deleted_at)
SELECT
    '00000000-0000-4000-8000-000000000001',
    '我的作品',
    NULL,
    NULL,
    NULL,
    0,
    strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
    strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
    NULL
WHERE EXISTS (SELECT 1 FROM documents) OR EXISTS (SELECT 1 FROM document_folders);

UPDATE documents
SET work_id = '00000000-0000-4000-8000-000000000001'
WHERE work_id IS NULL
  AND EXISTS (
      SELECT 1 FROM writer_works
      WHERE id = '00000000-0000-4000-8000-000000000001'
  );

UPDATE document_folders
SET work_id = '00000000-0000-4000-8000-000000000001'
WHERE work_id IS NULL
  AND EXISTS (
      SELECT 1 FROM writer_works
      WHERE id = '00000000-0000-4000-8000-000000000001'
  );

CREATE INDEX IF NOT EXISTS idx_documents_work_id
    ON documents (work_id) WHERE deleted_at IS NULL;

CREATE INDEX IF NOT EXISTS idx_document_folders_work_id
    ON document_folders (work_id);
