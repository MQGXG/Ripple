-- 0001_init.sql
-- 初始 schema。所有时间字段使用 UTC ISO 8601 文本；主键使用 UUID 文本。

PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS schema_metadata (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS app_settings (
    key        TEXT PRIMARY KEY,
    value_json TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- 书库 ------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS books (
    id            TEXT PRIMARY KEY,
    title         TEXT NOT NULL,
    subtitle      TEXT,
    authors_json  TEXT NOT NULL DEFAULT '[]',
    publisher     TEXT,
    published_at  TEXT,
    language      TEXT,
    description   TEXT,
    cover_path    TEXT,
    source_format TEXT NOT NULL,
    is_favorite   INTEGER NOT NULL DEFAULT 0,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL,
    deleted_at    TEXT
);

CREATE TABLE IF NOT EXISTS book_files (
    id                TEXT PRIMARY KEY,
    book_id           TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    relative_path     TEXT NOT NULL,
    original_filename TEXT NOT NULL,
    file_format       TEXT NOT NULL,
    mime_type         TEXT,
    file_size         INTEGER NOT NULL DEFAULT 0,
    file_hash         TEXT NOT NULL,
    imported_at       TEXT NOT NULL,
    UNIQUE (book_id, file_hash)
);

CREATE TABLE IF NOT EXISTS book_chapters (
    id          TEXT PRIMARY KEY,
    book_id     TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    parent_id   TEXT REFERENCES book_chapters(id) ON DELETE CASCADE,
    title       TEXT NOT NULL,
    href        TEXT,
    order_index INTEGER NOT NULL DEFAULT 0
);

-- 阅读 ------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS reading_progress (
    id               TEXT PRIMARY KEY,
    book_id          TEXT NOT NULL UNIQUE REFERENCES books(id) ON DELETE CASCADE,
    locator_json     TEXT NOT NULL,
    progress_percent REAL NOT NULL DEFAULT 0,
    last_read_at     TEXT NOT NULL,
    updated_at       TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS bookmarks (
    id           TEXT PRIMARY KEY,
    book_id      TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    locator_json TEXT NOT NULL,
    label        TEXT,
    created_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE TABLE IF NOT EXISTS highlights (
    id            TEXT PRIMARY KEY,
    book_id       TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    locator_json  TEXT NOT NULL,
    selected_text TEXT NOT NULL,
    color         TEXT,
    created_at    TEXT NOT NULL,
    updated_at    TEXT NOT NULL,
    deleted_at    TEXT
);

CREATE TABLE IF NOT EXISTS annotations (
    id           TEXT PRIMARY KEY,
    highlight_id TEXT NOT NULL REFERENCES highlights(id) ON DELETE CASCADE,
    book_id      TEXT NOT NULL REFERENCES books(id) ON DELETE CASCADE,
    content      TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

-- 写作 ------------------------------------------------------------------

CREATE TABLE IF NOT EXISTS document_folders (
    id          TEXT PRIMARY KEY,
    parent_id   TEXT REFERENCES document_folders(id) ON DELETE CASCADE,
    name        TEXT NOT NULL,
    order_index INTEGER NOT NULL DEFAULT 0,
    created_at  TEXT NOT NULL,
    updated_at  TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS documents (
    id           TEXT PRIMARY KEY,
    folder_id    TEXT REFERENCES document_folders(id) ON DELETE SET NULL,
    title        TEXT NOT NULL,
    content_json TEXT NOT NULL,
    content_text TEXT NOT NULL DEFAULT '',
    word_count   INTEGER NOT NULL DEFAULT 0,
    revision     INTEGER NOT NULL DEFAULT 0,
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE TABLE IF NOT EXISTS document_versions (
    id             TEXT PRIMARY KEY,
    document_id    TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    version_number INTEGER NOT NULL,
    content_json   TEXT NOT NULL,
    content_text   TEXT NOT NULL,
    change_summary TEXT,
    created_at     TEXT NOT NULL,
    UNIQUE (document_id, version_number)
);

CREATE TABLE IF NOT EXISTS document_assets (
    id            TEXT PRIMARY KEY,
    document_id   TEXT NOT NULL REFERENCES documents(id) ON DELETE CASCADE,
    relative_path TEXT NOT NULL,
    mime_type     TEXT,
    created_at    TEXT NOT NULL
);

-- 知识整理 --------------------------------------------------------------

CREATE TABLE IF NOT EXISTS excerpts (
    id                  TEXT PRIMARY KEY,
    book_id             TEXT REFERENCES books(id) ON DELETE SET NULL,
    document_id         TEXT REFERENCES documents(id) ON DELETE SET NULL,
    chapter_id          TEXT REFERENCES book_chapters(id) ON DELETE SET NULL,
    source_locator_json TEXT,
    content             TEXT NOT NULL,
    note                TEXT,
    created_at          TEXT NOT NULL,
    updated_at          TEXT NOT NULL,
    deleted_at          TEXT
);

CREATE TABLE IF NOT EXISTS notes (
    id           TEXT PRIMARY KEY,
    title        TEXT,
    content_json TEXT NOT NULL,
    content_text TEXT NOT NULL DEFAULT '',
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE TABLE IF NOT EXISTS knowledge_cards (
    id           TEXT PRIMARY KEY,
    title        TEXT NOT NULL,
    content_json TEXT NOT NULL,
    content_text TEXT NOT NULL DEFAULT '',
    created_at   TEXT NOT NULL,
    updated_at   TEXT NOT NULL,
    deleted_at   TEXT
);

CREATE TABLE IF NOT EXISTS tags (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL UNIQUE,
    color      TEXT,
    created_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS entity_tags (
    id          TEXT PRIMARY KEY,
    tag_id      TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    entity_type TEXT NOT NULL,
    entity_id   TEXT NOT NULL,
    created_at  TEXT NOT NULL,
    UNIQUE (tag_id, entity_type, entity_id)
);

CREATE TABLE IF NOT EXISTS relations (
    id            TEXT PRIMARY KEY,
    source_type   TEXT NOT NULL,
    source_id     TEXT NOT NULL,
    target_type   TEXT NOT NULL,
    target_id     TEXT NOT NULL,
    relation_type TEXT NOT NULL,
    created_at    TEXT NOT NULL,
    UNIQUE (source_type, source_id, target_type, target_id, relation_type)
);

CREATE TABLE IF NOT EXISTS citations (
    id          TEXT PRIMARY KEY,
    source_type TEXT NOT NULL,
    source_id   TEXT NOT NULL,
    target_type TEXT NOT NULL,
    target_id   TEXT NOT NULL,
    locator_json TEXT,
    created_at  TEXT NOT NULL
);

-- 附件与运维 ------------------------------------------------------------

CREATE TABLE IF NOT EXISTS attachments (
    id            TEXT PRIMARY KEY,
    owner_type    TEXT NOT NULL,
    owner_id      TEXT NOT NULL,
    relative_path TEXT NOT NULL,
    mime_type     TEXT,
    file_size     INTEGER NOT NULL DEFAULT 0,
    file_hash     TEXT,
    created_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS pending_cleanup (
    id            TEXT PRIMARY KEY,
    relative_path TEXT NOT NULL,
    reason        TEXT,
    attempts      INTEGER NOT NULL DEFAULT 0,
    last_error    TEXT,
    created_at    TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS search_history (
    id          TEXT PRIMARY KEY,
    query       TEXT NOT NULL,
    searched_at TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS backup_records (
    id            TEXT PRIMARY KEY,
    relative_path TEXT NOT NULL,
    size_bytes    INTEGER NOT NULL DEFAULT 0,
    sha256        TEXT,
    created_at    TEXT NOT NULL
);

-- 索引 ------------------------------------------------------------------

CREATE INDEX IF NOT EXISTS idx_books_updated_at ON books (updated_at DESC);
CREATE INDEX IF NOT EXISTS idx_books_favorite ON books (is_favorite) WHERE is_favorite = 1;
CREATE INDEX IF NOT EXISTS idx_book_files_book_id ON book_files (book_id);
CREATE INDEX IF NOT EXISTS idx_book_chapters_book_id ON book_chapters (book_id, order_index);
CREATE INDEX IF NOT EXISTS idx_highlights_book_id ON highlights (book_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_annotations_highlight_id ON annotations (highlight_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_documents_folder_id ON documents (folder_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_documents_updated_at ON documents (updated_at DESC) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_excerpts_book_id ON excerpts (book_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_excerpts_document_id ON excerpts (document_id) WHERE deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS idx_entity_tags_entity ON entity_tags (entity_type, entity_id);
CREATE INDEX IF NOT EXISTS idx_relations_source ON relations (source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_relations_target ON relations (target_type, target_id);
CREATE INDEX IF NOT EXISTS idx_citations_source ON citations (source_type, source_id);
CREATE INDEX IF NOT EXISTS idx_citations_target ON citations (target_type, target_id);
CREATE INDEX IF NOT EXISTS idx_pending_cleanup_created_at ON pending_cleanup (created_at);

INSERT OR REPLACE INTO schema_metadata (key, value) VALUES ('schema_version', '1');
