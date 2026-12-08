-- 全局搜索：按实体拆分的 FTS5 索引，使用 trigram 支持中文子串检索。
-- FTS 表只做检索与摘要；结果查询会回表过滤软删除。

CREATE VIRTUAL TABLE IF NOT EXISTS search_books USING fts5(
    entity_id UNINDEXED,
    title,
    authors,
    description,
    tokenize = 'trigram'
);

CREATE VIRTUAL TABLE IF NOT EXISTS search_chapters USING fts5(
    entity_id UNINDEXED,
    book_id UNINDEXED,
    title,
    tokenize = 'trigram'
);

CREATE VIRTUAL TABLE IF NOT EXISTS search_documents USING fts5(
    entity_id UNINDEXED,
    work_id UNINDEXED,
    title,
    body,
    tokenize = 'trigram'
);

CREATE VIRTUAL TABLE IF NOT EXISTS search_excerpts USING fts5(
    entity_id UNINDEXED,
    book_id UNINDEXED,
    document_id UNINDEXED,
    content,
    note,
    tokenize = 'trigram'
);

CREATE VIRTUAL TABLE IF NOT EXISTS search_notes USING fts5(
    entity_id UNINDEXED,
    title,
    body,
    tokenize = 'trigram'
);

-- 书库：书籍元数据
CREATE TRIGGER IF NOT EXISTS search_books_ai AFTER INSERT ON books BEGIN
    INSERT INTO search_books(rowid, entity_id, title, authors, description)
    VALUES (new.rowid, new.id, new.title, new.authors_json, COALESCE(new.description, ''));
END;

CREATE TRIGGER IF NOT EXISTS search_books_au AFTER UPDATE ON books BEGIN
    DELETE FROM search_books WHERE rowid = old.rowid;
    INSERT INTO search_books(rowid, entity_id, title, authors, description)
    VALUES (new.rowid, new.id, new.title, new.authors_json, COALESCE(new.description, ''));
END;

CREATE TRIGGER IF NOT EXISTS search_books_ad AFTER DELETE ON books BEGIN
    DELETE FROM search_books WHERE rowid = old.rowid;
END;

-- 书库：章节标题
CREATE TRIGGER IF NOT EXISTS search_chapters_ai AFTER INSERT ON book_chapters BEGIN
    INSERT INTO search_chapters(rowid, entity_id, book_id, title)
    VALUES (new.rowid, new.id, new.book_id, new.title);
END;

CREATE TRIGGER IF NOT EXISTS search_chapters_au AFTER UPDATE ON book_chapters BEGIN
    DELETE FROM search_chapters WHERE rowid = old.rowid;
    INSERT INTO search_chapters(rowid, entity_id, book_id, title)
    VALUES (new.rowid, new.id, new.book_id, new.title);
END;

CREATE TRIGGER IF NOT EXISTS search_chapters_ad AFTER DELETE ON book_chapters BEGIN
    DELETE FROM search_chapters WHERE rowid = old.rowid;
END;

-- 写作：章节正文
CREATE TRIGGER IF NOT EXISTS search_documents_ai AFTER INSERT ON documents BEGIN
    INSERT INTO search_documents(rowid, entity_id, work_id, title, body)
    VALUES (new.rowid, new.id, COALESCE(new.work_id, ''), new.title, new.content_text);
END;

CREATE TRIGGER IF NOT EXISTS search_documents_au AFTER UPDATE ON documents BEGIN
    DELETE FROM search_documents WHERE rowid = old.rowid;
    INSERT INTO search_documents(rowid, entity_id, work_id, title, body)
    VALUES (new.rowid, new.id, COALESCE(new.work_id, ''), new.title, new.content_text);
END;

CREATE TRIGGER IF NOT EXISTS search_documents_ad AFTER DELETE ON documents BEGIN
    DELETE FROM search_documents WHERE rowid = old.rowid;
END;

-- 知识整理：摘录
CREATE TRIGGER IF NOT EXISTS search_excerpts_ai AFTER INSERT ON excerpts BEGIN
    INSERT INTO search_excerpts(rowid, entity_id, book_id, document_id, content, note)
    VALUES (
        new.rowid,
        new.id,
        COALESCE(new.book_id, ''),
        COALESCE(new.document_id, ''),
        new.content,
        COALESCE(new.note, '')
    );
END;

CREATE TRIGGER IF NOT EXISTS search_excerpts_au AFTER UPDATE ON excerpts BEGIN
    DELETE FROM search_excerpts WHERE rowid = old.rowid;
    INSERT INTO search_excerpts(rowid, entity_id, book_id, document_id, content, note)
    VALUES (
        new.rowid,
        new.id,
        COALESCE(new.book_id, ''),
        COALESCE(new.document_id, ''),
        new.content,
        COALESCE(new.note, '')
    );
END;

CREATE TRIGGER IF NOT EXISTS search_excerpts_ad AFTER DELETE ON excerpts BEGIN
    DELETE FROM search_excerpts WHERE rowid = old.rowid;
END;

-- 知识整理：笔记
CREATE TRIGGER IF NOT EXISTS search_notes_ai AFTER INSERT ON notes BEGIN
    INSERT INTO search_notes(rowid, entity_id, title, body)
    VALUES (new.rowid, new.id, COALESCE(new.title, ''), new.content_text);
END;

CREATE TRIGGER IF NOT EXISTS search_notes_au AFTER UPDATE ON notes BEGIN
    DELETE FROM search_notes WHERE rowid = old.rowid;
    INSERT INTO search_notes(rowid, entity_id, title, body)
    VALUES (new.rowid, new.id, COALESCE(new.title, ''), new.content_text);
END;

CREATE TRIGGER IF NOT EXISTS search_notes_ad AFTER DELETE ON notes BEGIN
    DELETE FROM search_notes WHERE rowid = old.rowid;
END;

-- 回填现有数据
INSERT INTO search_books(rowid, entity_id, title, authors, description)
SELECT rowid, id, title, authors_json, COALESCE(description, '') FROM books;

INSERT INTO search_chapters(rowid, entity_id, book_id, title)
SELECT rowid, id, book_id, title FROM book_chapters;

INSERT INTO search_documents(rowid, entity_id, work_id, title, body)
SELECT rowid, id, COALESCE(work_id, ''), title, content_text FROM documents;

INSERT INTO search_excerpts(rowid, entity_id, book_id, document_id, content, note)
SELECT
    rowid,
    id,
    COALESCE(book_id, ''),
    COALESCE(document_id, ''),
    content,
    COALESCE(note, '')
FROM excerpts;

INSERT INTO search_notes(rowid, entity_id, title, body)
SELECT rowid, id, COALESCE(title, ''), content_text FROM notes;
