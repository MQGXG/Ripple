-- 0007_content_color_palette.sql
-- 内容上色分类颜色：引号 / 括号 / 标点 / 数字 / 字母 / 特殊标记。

ALTER TABLE content_color_settings ADD COLUMN quote_color TEXT NOT NULL DEFAULT 'cinnabar';
ALTER TABLE content_color_settings ADD COLUMN bracket_color TEXT NOT NULL DEFAULT 'azure';
ALTER TABLE content_color_settings ADD COLUMN punctuation_color TEXT NOT NULL DEFAULT 'teal';
ALTER TABLE content_color_settings ADD COLUMN number_color TEXT NOT NULL DEFAULT 'amber';
ALTER TABLE content_color_settings ADD COLUMN english_color TEXT NOT NULL DEFAULT 'indigo';
ALTER TABLE content_color_settings ADD COLUMN marker_color TEXT NOT NULL DEFAULT 'plum';
