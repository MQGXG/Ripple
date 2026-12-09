use chrono::Utc;
use serde_json::Value;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::document::{count_words, document_text, EMPTY_DOCUMENT_JSON};
use crate::domain::memo::{Memo, MemoListPage, MemoStatus};
use crate::error::AppError;
use crate::infrastructure::database::repositories::memo_repository::MemoRepository;

const MAX_TITLE_CHARS: usize = 200;
const MAX_QUERY_CHARS: usize = 100;
const MAX_JSON_BYTES: usize = 10 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 2_000_000;
const DEFAULT_LIMIT: i64 = 100;
const MAX_LIMIT: i64 = 500;
const DEFAULT_TITLE: &str = "无标题备忘录";

pub struct ListMemosInput {
    pub status: Option<String>,
    pub query: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

pub struct CreateMemoInput {
    pub title: Option<String>,
    pub content_json: Option<Value>,
}

pub struct UpdateMemoInput {
    pub id: String,
    pub base_revision: i64,
    pub content_json: Value,
}

pub struct RenameMemoInput {
    pub id: String,
    pub title: String,
}

pub struct MemoService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> MemoService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, input: ListMemosInput) -> Result<MemoListPage, AppError> {
        let status = parse_status(input.status.as_deref())?;
        let query_text = normalize_query(input.query)?;
        let limit = clamp_limit(input.limit);
        let offset = i64::from(input.offset.unwrap_or(0));
        let repository = MemoRepository::new(self.pool);

        let items = repository
            .list(status, query_text.as_deref(), limit, offset)
            .await?;
        let total = repository.count(status, query_text.as_deref()).await?;

        Ok(MemoListPage { items, total })
    }

    pub async fn get(&self, id: &str) -> Result<Memo, AppError> {
        let id = normalize_id(id)?;
        MemoRepository::new(self.pool)
            .get(&id)
            .await?
            .ok_or_else(memo_not_found)
    }

    pub async fn create(&self, input: CreateMemoInput) -> Result<Memo, AppError> {
        let title = normalize_title(input.title)?;
        let (content_json, content_text, word_count) = match input.content_json {
            Some(value) => normalize_content(value)?,
            None => normalize_empty_content()?,
        };

        let now = Utc::now().to_rfc3339();
        let memo = Memo {
            id: Uuid::new_v4().to_string(),
            title,
            content_json,
            content_text,
            word_count,
            revision: 0,
            created_at: now.clone(),
            updated_at: now,
            deleted_at: None,
        };

        let mut tx = self.pool.begin().await?;
        MemoRepository::create_in(&mut tx, &memo).await?;
        tx.commit().await?;

        MemoRepository::new(self.pool)
            .get(&memo.id)
            .await?
            .ok_or_else(memo_not_found)
    }

    pub async fn update(&self, input: UpdateMemoInput) -> Result<Memo, AppError> {
        let id = normalize_id(&input.id)?;

        if input.base_revision < 0 {
            return Err(invalid("baseRevision 非法"));
        }

        let (content_json, content_text, word_count) = normalize_content(input.content_json)?;
        let repository = MemoRepository::new(self.pool);
        let existing = repository.get(&id).await?.ok_or_else(memo_not_found)?;

        if existing.revision != input.base_revision {
            return Err(revision_conflict(existing.revision));
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let updated = MemoRepository::update_content_in(
            &mut tx,
            &id,
            input.base_revision,
            &content_json,
            &content_text,
            word_count,
            &now,
        )
        .await?;

        if !updated {
            tx.rollback().await?;
            return Err(update_conflict(self.pool, &id).await);
        }

        tx.commit().await?;
        repository.get(&id).await?.ok_or_else(memo_not_found)
    }

    pub async fn rename(&self, input: RenameMemoInput) -> Result<Memo, AppError> {
        let id = normalize_id(&input.id)?;
        let title = normalize_title(Some(input.title))?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !MemoRepository::rename_in(&mut tx, &id, &title, &now).await? {
            tx.rollback().await?;
            return Err(memo_not_found());
        }

        tx.commit().await?;
        MemoRepository::new(self.pool)
            .get(&id)
            .await?
            .ok_or_else(memo_not_found)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !MemoRepository::soft_delete_in(&mut tx, &id, &now).await? {
            tx.rollback().await?;
            return Err(memo_not_found());
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn restore(&self, id: &str) -> Result<Memo, AppError> {
        let id = normalize_id(id)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !MemoRepository::restore_in(&mut tx, &id, &now).await? {
            tx.rollback().await?;
            return Err(memo_not_found());
        }

        tx.commit().await?;
        MemoRepository::new(self.pool)
            .get(&id)
            .await?
            .ok_or_else(memo_not_found)
    }

    pub async fn purge(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id)?;
        let memo = MemoRepository::new(self.pool)
            .get_any(&id)
            .await?
            .ok_or_else(memo_not_found)?;

        if memo.deleted_at.is_none() {
            return Err(invalid("请先将备忘录移入回收站"));
        }

        let mut tx = self.pool.begin().await?;

        if !MemoRepository::hard_delete_in(&mut tx, &id).await? {
            tx.rollback().await?;
            return Err(memo_not_found());
        }

        tx.commit().await?;
        Ok(())
    }
}

fn normalize_content(value: Value) -> Result<(String, String, i64), AppError> {
    let object = value
        .as_object()
        .ok_or_else(|| invalid("备忘录内容必须是 JSON 对象"))?;

    if object.get("type").and_then(Value::as_str) != Some("doc") {
        return Err(invalid("备忘录内容根节点必须是 doc"));
    }

    if let Some(content) = object.get("content") {
        if !content.is_array() {
            return Err(invalid("备忘录 content 必须是数组"));
        }
    }

    let content_json =
        serde_json::to_string(&value).map_err(|_| invalid("备忘录内容不是合法 JSON"))?;

    if content_json.len() > MAX_JSON_BYTES {
        return Err(invalid(format!(
            "备忘录内容超过 {} MB",
            MAX_JSON_BYTES / 1024 / 1024
        )));
    }

    let content_text = document_text(&value);

    if content_text.chars().count() > MAX_TEXT_CHARS {
        return Err(invalid(format!("备忘录文本超过 {MAX_TEXT_CHARS} 个字符")));
    }

    let word_count = count_words(&content_text);
    Ok((content_json, content_text, word_count))
}

fn normalize_empty_content() -> Result<(String, String, i64), AppError> {
    let value: Value =
        serde_json::from_str(EMPTY_DOCUMENT_JSON).map_err(|_| invalid("默认备忘录内容非法"))?;
    normalize_content(value)
}

fn normalize_title(title: Option<String>) -> Result<String, AppError> {
    let Some(title) = title else {
        return Ok(DEFAULT_TITLE.to_string());
    };

    let title = title.trim();

    if title.is_empty() {
        return Ok(DEFAULT_TITLE.to_string());
    }

    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid(format!(
            "备忘录标题不能超过 {MAX_TITLE_CHARS} 个字符"
        )));
    }

    if title.chars().any(char::is_control) {
        return Err(invalid("备忘录标题包含控制字符"));
    }

    Ok(title.to_string())
}

fn normalize_id(id: &str) -> Result<String, AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > 64 {
        return Err(invalid("备忘录 ID 非法"));
    }

    Ok(id.to_string())
}

fn normalize_query(query: Option<String>) -> Result<Option<String>, AppError> {
    let Some(query) = query else {
        return Ok(None);
    };

    let query = query.trim();

    if query.is_empty() {
        return Ok(None);
    }

    if query.chars().count() > MAX_QUERY_CHARS {
        return Err(invalid(format!("搜索词不能超过 {MAX_QUERY_CHARS} 个字符")));
    }

    Ok(Some(query.to_string()))
}

fn parse_status(status: Option<&str>) -> Result<MemoStatus, AppError> {
    match status.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("active") => Ok(MemoStatus::Active),
        Some("deleted") => Ok(MemoStatus::Deleted),
        Some(_) => Err(invalid("备忘录状态非法")),
    }
}

fn clamp_limit(limit: Option<u32>) -> i64 {
    match limit {
        Some(value) => i64::from(value).clamp(1, MAX_LIMIT),
        None => DEFAULT_LIMIT,
    }
}

async fn update_conflict(pool: &SqlitePool, memo_id: &str) -> AppError {
    match MemoRepository::new(pool).get_any(memo_id).await {
        Ok(Some(memo)) if memo.deleted_at.is_none() => revision_conflict(memo.revision),
        _ => memo_not_found(),
    }
}

fn memo_not_found() -> AppError {
    AppError::business("MEMO_NOT_FOUND", "备忘录不存在或已删除")
}

fn revision_conflict(current_revision: i64) -> AppError {
    AppError::business_with_details(
        "MEMO_REVISION_CONFLICT",
        "备忘录已被其他窗口修改，请重新加载",
        serde_json::json!({ "currentRevision": current_revision }),
    )
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("MEMO_INVALID_INPUT", message)
}

#[cfg(test)]
#[path = "memos_tests.rs"]
mod tests;
