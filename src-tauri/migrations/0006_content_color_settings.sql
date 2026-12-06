-- 0006_content_color_settings.sql
-- 内容上色开关：总开关 + 引号 / 括号 / 标点 / 数字 / 字母 / 特殊标记分类开关。

CREATE TABLE IF NOT EXISTS content_color_settings (
    id          TEXT PRIMARY KEY,
    enabled     INTEGER NOT NULL DEFAULT 0,
    quote       INTEGER NOT NULL DEFAULT 1,
    bracket     INTEGER NOT NULL DEFAULT 1,
    punctuation INTEGER NOT NULL DEFAULT 1,
    number      INTEGER NOT NULL DEFAULT 1,
    english     INTEGER NOT NULL DEFAULT 1,
    marker      INTEGER NOT NULL DEFAULT 1,
    updated_at  TEXT NOT NULL
);
