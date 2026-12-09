-- 0018_memos_fts.sql
-- 把备忘录接入全局搜索：独立 FTS 表 + 触发器 + 存量回填。
-- 与 0015 保持一致：只索引可检索字段，结果查询回表过滤软删除。
CREATE VIRTUAL TABLE IF NOT EXISTS search_memos USING fts5(
    entity_id UNINDEXED,
    title,
    body,
    tokenize = 'trigram'
);

CREATE TRIGGER IF NOT EXISTS search_memos_ai AFTER INSERT ON memos BEGIN
    INSERT INTO search_memos(rowid, entity_id, title, body)
    VALUES (new.rowid, new.id, COALESCE(new.title, ''), COALESCE(new.content_text, ''));
END;

CREATE TRIGGER IF NOT EXISTS search_memos_au AFTER UPDATE ON memos BEGIN
    DELETE FROM search_memos WHERE rowid = old.rowid;
    INSERT INTO search_memos(rowid, entity_id, title, body)
    VALUES (new.rowid, new.id, COALESCE(new.title, ''), COALESCE(new.content_text, ''));
END;

CREATE TRIGGER IF NOT EXISTS search_memos_ad AFTER DELETE ON memos BEGIN
    DELETE FROM search_memos WHERE rowid = old.rowid;
END;

-- 回填现有备忘录
INSERT INTO search_memos(rowid, entity_id, title, body)
SELECT rowid, id, COALESCE(title, ''), COALESCE(content_text, '') FROM memos;
