-- 0004_reading_metrics.sql
-- 为阅读会话补充字数与页数，用于阅读速度、页数与按书统计。

ALTER TABLE reading_sessions ADD COLUMN characters_read INTEGER NOT NULL DEFAULT 0;
ALTER TABLE reading_sessions ADD COLUMN pages_read INTEGER NOT NULL DEFAULT 0;
