use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::writer_work::{WriterWork, WriterWorkSummary};
use crate::error::AppError;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;

const MAX_TITLE_CHARS: usize = 40;
const MAX_AUTHOR_CHARS: usize = 40;
const MAX_DESCRIPTION_CHARS: usize = 600;

pub struct CreateWriterWorkInput {
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
}

pub struct UpdateWriterWorkInput {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
}

pub struct WriterWorkService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WriterWorkService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, include_deleted: bool) -> Result<Vec<WriterWorkSummary>, AppError> {
        WriterWorkRepository::new(self.pool)
            .list(include_deleted)
            .await
    }

    pub async fn get_summary(&self, id: &str) -> Result<WriterWorkSummary, AppError> {
        let id = normalize_id(id)?;
        WriterWorkRepository::new(self.pool)
            .get_summary(&id)
            .await?
            .ok_or_else(work_not_found)
    }

    pub async fn create(
        &self,
        input: CreateWriterWorkInput,
    ) -> Result<WriterWorkSummary, AppError> {
        let title = normalize_required_text(&input.title, MAX_TITLE_CHARS, "作品名称")?;
        let author = normalize_optional_text(input.author, MAX_AUTHOR_CHARS, "作者名", true)?;
        let description =
            normalize_optional_text(input.description, MAX_DESCRIPTION_CHARS, "简介", true)?;
        let repository = WriterWorkRepository::new(self.pool);
        let now = Utc::now().to_rfc3339();
        let work = WriterWork {
            id: Uuid::new_v4().to_string(),
            title,
            author,
            description,
            cover_path: None,
            sort_order: repository.next_sort_order().await?,
            created_at: now.clone(),
            updated_at: now,
            deleted_at: None,
        };

        let mut tx = self.pool.begin().await?;
        WriterWorkRepository::create_in(&mut tx, &work).await?;
        tx.commit().await?;

        repository
            .get_summary(&work.id)
            .await?
            .ok_or_else(work_not_found)
    }

    pub async fn update(
        &self,
        input: UpdateWriterWorkInput,
    ) -> Result<WriterWorkSummary, AppError> {
        let id = normalize_id(&input.id)?;
        let title = normalize_required_text(&input.title, MAX_TITLE_CHARS, "作品名称")?;
        let author = normalize_optional_text(input.author, MAX_AUTHOR_CHARS, "作者名", true)?;
        let description =
            normalize_optional_text(input.description, MAX_DESCRIPTION_CHARS, "简介", true)?;
        let repository = WriterWorkRepository::new(self.pool);

        if repository.get_active(&id).await?.is_none() {
            return Err(work_not_found());
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !WriterWorkRepository::update_meta_in(
            &mut tx,
            &id,
            &title,
            author.as_deref(),
            description.as_deref(),
            &now,
        )
        .await?
        {
            tx.rollback().await?;
            return Err(work_not_found());
        }

        tx.commit().await?;

        repository
            .get_summary(&id)
            .await?
            .ok_or_else(work_not_found)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !WriterWorkRepository::soft_delete_in(&mut tx, &id, &now).await? {
            tx.rollback().await?;
            return Err(work_not_found());
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn restore(&self, id: &str) -> Result<WriterWorkSummary, AppError> {
        let id = normalize_id(id)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !WriterWorkRepository::restore_in(&mut tx, &id, &now).await? {
            tx.rollback().await?;
            return Err(work_not_found());
        }

        tx.commit().await?;

        WriterWorkRepository::new(self.pool)
            .get_summary(&id)
            .await?
            .ok_or_else(work_not_found)
    }
}

fn normalize_id(id: &str) -> Result<String, AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > 64 {
        return Err(invalid("作品 ID 非法"));
    }

    Ok(id.to_string())
}

fn normalize_required_text(value: &str, max_chars: usize, field: &str) -> Result<String, AppError> {
    let value = value.trim();

    if value.is_empty() {
        return Err(invalid(format!("{field}不能为空")));
    }

    if value.chars().count() > max_chars {
        return Err(invalid(format!("{field}不能超过 {max_chars} 个字符")));
    }

    if value.chars().any(char::is_control) {
        return Err(invalid(format!("{field}包含控制字符")));
    }

    Ok(value.to_string())
}

fn normalize_optional_text(
    value: Option<String>,
    max_chars: usize,
    field: &str,
    allow_newlines: bool,
) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };

    let value = value.trim();

    if value.is_empty() {
        return Ok(None);
    }

    if value.chars().count() > max_chars {
        return Err(invalid(format!("{field}不能超过 {max_chars} 个字符")));
    }

    if value
        .chars()
        .any(|ch| ch.is_control() && !(allow_newlines && matches!(ch, '\n' | '\r' | '\t')))
    {
        return Err(invalid(format!("{field}包含控制字符")));
    }

    Ok(Some(value.to_string()))
}

fn work_not_found() -> AppError {
    AppError::business("WRITER_WORK_NOT_FOUND", "作品不存在或已删除")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_WORK_INVALID_INPUT", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memory database");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations");

        pool
    }

    async fn create(service: &WriterWorkService<'_>, title: &str) -> WriterWorkSummary {
        service
            .create(CreateWriterWorkInput {
                title: title.to_string(),
                author: Some("作者".to_string()),
                description: Some("简介".to_string()),
            })
            .await
            .expect("create work")
    }

    #[tokio::test]
    async fn creates_updates_lists_and_recycles_works() {
        let pool = test_pool().await;
        let service = WriterWorkService::new(&pool);
        let first = create(&service, "第一本").await;
        let second = create(&service, "第二本").await;
        assert_eq!(first.work.sort_order, 0);
        assert_eq!(second.work.sort_order, 1);

        let works = service.list(false).await.expect("list");
        assert_eq!(works.len(), 2);
        assert_eq!(works[0].work.title, "第一本");
        assert_eq!(works[0].chapter_count, 0);
        assert_eq!(works[0].word_count, 0);

        let updated = service
            .update(UpdateWriterWorkInput {
                id: first.work.id.clone(),
                title: "改名".to_string(),
                author: None,
                description: Some("新简介".to_string()),
            })
            .await
            .expect("update");
        assert_eq!(updated.work.title, "改名");
        assert_eq!(updated.work.author, None);
        assert_eq!(updated.work.description.as_deref(), Some("新简介"));

        service.delete(&second.work.id).await.expect("delete");
        assert_eq!(service.list(false).await.expect("active").len(), 1);
        assert_eq!(service.list(true).await.expect("deleted").len(), 1);

        let restored = service.restore(&second.work.id).await.expect("restore");
        assert_eq!(restored.work.title, "第二本");
        assert_eq!(service.list(false).await.expect("active").len(), 2);
    }

    #[tokio::test]
    async fn rejects_blank_and_oversized_fields() {
        let pool = test_pool().await;
        let service = WriterWorkService::new(&pool);

        let error = service
            .create(CreateWriterWorkInput {
                title: "   ".to_string(),
                author: None,
                description: None,
            })
            .await
            .expect_err("blank");
        assert_eq!(error.code(), "WRITER_WORK_INVALID_INPUT");

        let error = service
            .create(CreateWriterWorkInput {
                title: "长".repeat(41),
                author: None,
                description: None,
            })
            .await
            .expect_err("long");
        assert_eq!(error.code(), "WRITER_WORK_INVALID_INPUT");

        let error = service
            .create(CreateWriterWorkInput {
                title: "正常".to_string(),
                author: Some("长".repeat(41)),
                description: None,
            })
            .await
            .expect_err("long author");
        assert_eq!(error.code(), "WRITER_WORK_INVALID_INPUT");
    }
}
