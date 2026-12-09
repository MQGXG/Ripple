-- 0020_writer_characters_fts.sql
-- 把角色接入全局搜索：名称、别名、简介。结果查询回表过滤软删除与已删除作品。
CREATE VIRTUAL TABLE IF NOT EXISTS search_characters USING fts5(
    entity_id UNINDEXED,
    name,
    aliases,
    intro,
    tokenize = 'trigram'
);

CREATE TRIGGER IF NOT EXISTS search_characters_ai AFTER INSERT ON writer_characters BEGIN
    INSERT INTO search_characters(rowid, entity_id, name, aliases, intro)
    VALUES (
        new.rowid,
        new.id,
        COALESCE(new.name, ''),
        COALESCE(new.aliases_text, ''),
        COALESCE(new.intro_text, '')
    );
END;

CREATE TRIGGER IF NOT EXISTS search_characters_au AFTER UPDATE ON writer_characters BEGIN
    DELETE FROM search_characters WHERE rowid = old.rowid;
    INSERT INTO search_characters(rowid, entity_id, name, aliases, intro)
    VALUES (
        new.rowid,
        new.id,
        COALESCE(new.name, ''),
        COALESCE(new.aliases_text, ''),
        COALESCE(new.intro_text, '')
    );
END;

CREATE TRIGGER IF NOT EXISTS search_characters_ad AFTER DELETE ON writer_characters BEGIN
    DELETE FROM search_characters WHERE rowid = old.rowid;
END;

-- 回填现有角色
INSERT INTO search_characters(rowid, entity_id, name, aliases, intro)
SELECT rowid, id, COALESCE(name, ''), COALESCE(aliases_text, ''), COALESCE(intro_text, '')
FROM writer_characters;
