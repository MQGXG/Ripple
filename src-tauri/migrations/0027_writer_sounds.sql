-- 用户导入的码字音效：文件存于 library/sounds，元数据存本表。
CREATE TABLE IF NOT EXISTS writer_sounds (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    relative_path TEXT NOT NULL UNIQUE,
    hash          TEXT NOT NULL UNIQUE,
    format        TEXT NOT NULL,
    size_bytes    INTEGER NOT NULL,
    created_at    TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_writer_sounds_created_at
    ON writer_sounds (created_at, id);
