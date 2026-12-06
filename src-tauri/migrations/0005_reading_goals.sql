-- 0005_reading_goals.sql
-- 阅读目标：按日 / 周 / 月保存目标时长，0 表示未设置。

CREATE TABLE IF NOT EXISTS reading_goals (
    period         TEXT PRIMARY KEY,
    target_seconds INTEGER NOT NULL,
    updated_at     TEXT NOT NULL
);
