-- 0021_character_profile.sql
-- 角色档案增强：一句话简介、别名识别开关、自定义属性、设定文档绑定、正文高亮颜色。
-- 别名 JSON 从字符串数组升级为 [{ name, recognize }]；存量别名默认参与正文识别。

ALTER TABLE writer_characters ADD COLUMN tagline TEXT NOT NULL DEFAULT '';
ALTER TABLE writer_characters ADD COLUMN attributes_json TEXT NOT NULL DEFAULT '[]';
ALTER TABLE writer_characters ADD COLUMN profile_document_id TEXT REFERENCES documents(id) ON DELETE SET NULL;
ALTER TABLE writer_characters ADD COLUMN color TEXT NOT NULL DEFAULT '';

UPDATE writer_characters
SET aliases_json = (
    SELECT json_group_array(json_object('name', value, 'recognize', 1))
    FROM json_each(writer_characters.aliases_json)
)
WHERE json_valid(aliases_json)
  AND json_type(aliases_json) = 'array'
  AND json_array_length(aliases_json) > 0
  AND NOT EXISTS (
      SELECT 1 FROM json_each(writer_characters.aliases_json)
      WHERE json_type(value) <> 'text'
  );

CREATE INDEX IF NOT EXISTS idx_writer_characters_profile_document
    ON writer_characters (profile_document_id);
