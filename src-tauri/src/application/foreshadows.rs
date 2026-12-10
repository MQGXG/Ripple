use chrono::Utc;
use serde_json::Value;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::characters::{ensure_work_active, normalize_id};
use crate::domain::foreshadow::{Foreshadow, ForeshadowStatus};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::database::repositories::foreshadow_repository::{
    ForeshadowRepository, ForeshadowUpdate,
};

const MAX_TITLE_CHARS: usize = 200;
const MAX_DESCRIPTION_CHARS: usize = 2000;
const MAX_LOCATOR_CHARS: usize = 4000;
const MAX_LOCATOR_TEXT_CHARS: usize = 500;
const MAX_DOCUMENT_TITLE_CHARS: usize = 200;

pub struct CreateForeshadowInput {
    pub work_id: String,
    pub title: String,
    pub description: String,
    pub status: String,
    pub planted_locator: Option<Value>,
    pub recovered_locator: Option<Value>,
}

pub struct UpdateForeshadowInput {
    pub id: String,
    pub base_revision: i64,
    pub title: String,
    pub description: String,
    pub status: String,
    pub planted_locator: Option<Value>,
    pub recovered_locator: Option<Value>,
}

pub struct ForeshadowService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> ForeshadowService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    /// 活动伏笔；`status` 为空时返回全部状态。
    pub async fn list(
        &self,
        work_id: &str,
        status: Option<&str>,
    ) -> Result<Vec<Foreshadow>, AppError> {
        let work_id = normalize_id(work_id, "作品 ID")?;
        ensure_work_active(self.pool, &work_id).await?;

        let status = match status.map(str::trim).filter(|value| !value.is_empty()) {
            Some(raw) => {
                Some(ForeshadowStatus::parse(raw).ok_or_else(|| invalid("伏笔状态不正确"))?)
            }
            None => None,
        };

        ForeshadowRepository::new(self.pool)
            .list(&work_id, status, false)
            .await
    }

    pub async fn list_deleted(&self, work_id: &str) -> Result<Vec<Foreshadow>, AppError> {
        let work_id = normalize_id(work_id, "作品 ID")?;
        ensure_work_active(self.pool, &work_id).await?;

        ForeshadowRepository::new(self.pool)
            .list(&work_id, None, true)
            .await
    }

    pub async fn create(&self, input: CreateForeshadowInput) -> Result<Foreshadow, AppError> {
        let work_id = normalize_id(&input.work_id, "作品 ID")?;
        let title = normalize_title(&input.title)?;
        let description = normalize_description(&input.description)?;
        let status = normalize_status(&input.status)?;
        ensure_work_active(self.pool, &work_id).await?;

        let planted_locator_json =
            normalize_locator(self.pool, input.planted_locator, &work_id).await?;
        let recovered_locator_json =
            normalize_locator(self.pool, input.recovered_locator, &work_id).await?;

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let sort_order = ForeshadowRepository::next_sort_order_in(&mut tx, &work_id).await?;
        let foreshadow = Foreshadow {
            id: Uuid::new_v4().to_string(),
            work_id: work_id.clone(),
            title,
            description,
            status,
            planted_locator_json,
            recovered_locator_json,
            sort_order,
            revision: 0,
            created_at: now.clone(),
            updated_at: now,
            deleted_at: None,
        };

        ForeshadowRepository::create_in(&mut tx, &foreshadow).await?;
        tx.commit().await?;

        ForeshadowRepository::new(self.pool)
            .get(&foreshadow.id)
            .await?
            .ok_or_else(not_found)
    }

    pub async fn update(&self, input: UpdateForeshadowInput) -> Result<Foreshadow, AppError> {
        let id = normalize_id(&input.id, "伏笔 ID")?;

        if input.base_revision < 0 {
            return Err(invalid("伏笔版本号不正确"));
        }

        let title = normalize_title(&input.title)?;
        let description = normalize_description(&input.description)?;
        let status = normalize_status(&input.status)?;
        let repository = ForeshadowRepository::new(self.pool);
        let existing = repository.get(&id).await?.ok_or_else(not_found)?;
        let planted_locator_json =
            normalize_locator(self.pool, input.planted_locator, &existing.work_id).await?;
        let recovered_locator_json =
            normalize_locator(self.pool, input.recovered_locator, &existing.work_id).await?;

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        let updated = ForeshadowRepository::update_in(
            &mut tx,
            &ForeshadowUpdate {
                id: &id,
                base_revision: input.base_revision,
                title: &title,
                description: &description,
                status: status.as_str(),
                planted_locator_json: planted_locator_json.as_deref(),
                recovered_locator_json: recovered_locator_json.as_deref(),
                updated_at: &now,
            },
        )
        .await?;

        if !updated {
            tx.rollback().await?;
            return Err(AppError::business(
                "FORESHADOW_REVISION_CONFLICT",
                "伏笔已被修改，请刷新后重试",
            ));
        }

        tx.commit().await?;
        repository.get(&id).await?.ok_or_else(not_found)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id, "伏笔 ID")?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !ForeshadowRepository::soft_delete_in(&mut tx, &id, &now).await? {
            tx.rollback().await?;
            return Err(not_found());
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn restore(&self, id: &str) -> Result<Foreshadow, AppError> {
        let id = normalize_id(id, "伏笔 ID")?;
        let repository = ForeshadowRepository::new(self.pool);
        let existing = repository.get_any(&id).await?.ok_or_else(not_found)?;

        if existing.deleted_at.is_none() {
            return Err(invalid("伏笔未在回收站中"));
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let sort_order =
            ForeshadowRepository::next_sort_order_in(&mut tx, &existing.work_id).await?;

        if !ForeshadowRepository::restore_in(&mut tx, &id, sort_order, &now).await? {
            tx.rollback().await?;
            return Err(not_found());
        }

        tx.commit().await?;
        repository.get(&id).await?.ok_or_else(not_found)
    }

    pub async fn purge(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id, "伏笔 ID")?;
        let existing = ForeshadowRepository::new(self.pool)
            .get_any(&id)
            .await?
            .ok_or_else(not_found)?;

        if existing.deleted_at.is_none() {
            return Err(invalid("请先将伏笔移入回收站"));
        }

        let mut tx = self.pool.begin().await?;

        if !ForeshadowRepository::hard_delete_in(&mut tx, &id).await? {
            tx.rollback().await?;
            return Err(not_found());
        }

        tx.commit().await?;
        Ok(())
    }
}

fn normalize_status(raw: &str) -> Result<ForeshadowStatus, AppError> {
    let raw = raw.trim();

    if raw.is_empty() {
        return Ok(ForeshadowStatus::Unplanted);
    }

    ForeshadowStatus::parse(raw).ok_or_else(|| invalid("伏笔状态不正确"))
}

fn normalize_title(title: &str) -> Result<String, AppError> {
    let title = title.trim();

    if title.is_empty() {
        return Err(invalid("伏笔标题不能为空"));
    }

    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid(format!(
            "伏笔标题不能超过 {MAX_TITLE_CHARS} 个字符"
        )));
    }

    if title.chars().any(char::is_control) {
        return Err(invalid("伏笔标题包含控制字符"));
    }

    Ok(title.to_string())
}

fn normalize_description(description: &str) -> Result<String, AppError> {
    let description = description.trim();

    if description.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err(invalid(format!(
            "伏笔说明不能超过 {MAX_DESCRIPTION_CHARS} 个字符"
        )));
    }

    if description
        .chars()
        .any(|ch| ch.is_control() && ch != '\n' && ch != '\t')
    {
        return Err(invalid("伏笔说明包含控制字符"));
    }

    Ok(description.to_string())
}

/// 校验并规范化正文位置锚点。只接受指向当前作品文档的对象。
async fn normalize_locator(
    pool: &SqlitePool,
    value: Option<Value>,
    work_id: &str,
) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };

    if value.is_null() {
        return Ok(None);
    }

    let object = value
        .as_object()
        .ok_or_else(|| invalid("伏笔位置格式不正确"))?;

    let document_id = object
        .get("documentId")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("伏笔位置缺少文档"))?
        .to_string();

    let text = object
        .get("text")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| invalid("伏笔位置缺少原文"))?
        .to_string();

    if text.chars().count() > MAX_LOCATOR_TEXT_CHARS {
        return Err(invalid(format!(
            "伏笔原文位置不能超过 {MAX_LOCATOR_TEXT_CHARS} 个字符"
        )));
    }

    if document_id.chars().any(char::is_control) || text.chars().any(char::is_control) {
        return Err(invalid("伏笔位置包含控制字符"));
    }

    let document = DocumentRepository::new(pool)
        .get_any(&document_id)
        .await?
        .ok_or_else(|| invalid("伏笔位置对应文档不存在"))?;

    if document.work_id.as_deref() != Some(work_id) {
        return Err(invalid("伏笔位置不属于当前作品"));
    }

    let document_title = object
        .get("documentTitle")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .chars()
        .take(MAX_DOCUMENT_TITLE_CHARS)
        .collect::<String>();

    let from = object
        .get("from")
        .and_then(Value::as_i64)
        .unwrap_or(0)
        .max(0);
    let to = object.get("to").and_then(Value::as_i64).unwrap_or(0).max(0);

    let normalized = serde_json::json!({
        "documentId": document_id,
        "documentTitle": document_title,
        "from": from,
        "to": to,
        "text": text,
    });
    let raw = serde_json::to_string(&normalized).map_err(|_| invalid("伏笔位置序列化失败"))?;

    if raw.chars().count() > MAX_LOCATOR_CHARS {
        return Err(invalid("伏笔位置内容过长"));
    }

    Ok(Some(raw))
}

fn not_found() -> AppError {
    AppError::business("FORESHADOW_NOT_FOUND", "伏笔不存在或已删除")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("FORESHADOW_INVALID_INPUT", message)
}

#[cfg(test)]
#[path = "foreshadows_tests.rs"]
mod foreshadows_tests;
