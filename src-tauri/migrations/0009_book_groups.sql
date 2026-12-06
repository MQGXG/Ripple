CREATE TABLE IF NOT EXISTS book_groups (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL,
    sort_order INTEGER NOT NULL DEFAULT 0,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE UNIQUE INDEX IF NOT EXISTS idx_book_groups_name ON book_groups(name);

ALTER TABLE books ADD COLUMN group_id TEXT REFERENCES book_groups(id) ON DELETE SET NULL;

CREATE INDEX IF NOT EXISTS idx_books_group_id ON books(group_id);
