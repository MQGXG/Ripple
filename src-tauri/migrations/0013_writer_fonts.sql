-- 本地导入字体：文件存于 library/fonts，元数据存本表。
CREATE TABLE IF NOT EXISTS writer_fonts (
    id            TEXT PRIMARY KEY,
    name          TEXT NOT NULL,
    relative_path TEXT NOT NULL UNIQUE,
    hash          TEXT NOT NULL UNIQUE,
    format        TEXT NOT NULL,
    size_bytes    INTEGER NOT NULL,
    created_at    TEXT NOT NULL
);
