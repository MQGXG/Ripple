-- 章节稳定排序：按作品维护 sort_order，旧数据按创建时间回填。
ALTER TABLE documents ADD COLUMN sort_order INTEGER NOT NULL DEFAULT 0;

UPDATE documents
SET sort_order = (
    SELECT COUNT(*)
    FROM documents AS earlier
    WHERE COALESCE(earlier.work_id, '') = COALESCE(documents.work_id, '')
      AND (
          earlier.created_at < documents.created_at
          OR (earlier.created_at = documents.created_at AND earlier.id < documents.id)
      )
);

CREATE INDEX IF NOT EXISTS idx_documents_work_sort
    ON documents (work_id, sort_order) WHERE deleted_at IS NULL;
