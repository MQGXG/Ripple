use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::writer_work::WriterWorkGroup;
use crate::error::AppError;
use crate::infrastructure::database::repositories::writer_work_group_repository::WriterWorkGroupRepository;

const MAX_NAME_CHARS: usize = 40;

pub struct WriterWorkGroupService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WriterWorkGroupService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, include_hidden: bool) -> Result<Vec<WriterWorkGroup>, AppError> {
        WriterWorkGroupRepository::new(self.pool)
            .list(include_hidden)
            .await
    }

    pub async fn create(&self, name: &str) -> Result<WriterWorkGroup, AppError> {
        let name = normalize_name(name)?;
        let repository = WriterWorkGroupRepository::new(self.pool);

        if repository.name_exists(&name, None).await? {
            return Err(name_conflict());
        }

        let now = Utc::now().to_rfc3339();
        let group = WriterWorkGroup {
            id: Uuid::new_v4().to_string(),
            name,
            sort_order: repository.next_sort_order().await?,
            hidden_at: None,
            created_at: now.clone(),
            updated_at: now,
        };

        let mut tx = self.pool.begin().await?;
        WriterWorkGroupRepository::create_in(&mut tx, &group).await?;
        tx.commit().await?;

        Ok(group)
    }

    pub async fn rename(&self, id: &str, name: &str) -> Result<WriterWorkGroup, AppError> {
        let id = normalize_id(id)?;
        let name = normalize_name(name)?;
        let repository = WriterWorkGroupRepository::new(self.pool);

        if repository.get(&id).await?.is_none() {
            return Err(group_not_found());
        }

        if repository.name_exists(&name, Some(&id)).await? {
            return Err(name_conflict());
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !WriterWorkGroupRepository::rename_in(&mut tx, &id, &name, &now).await? {
            tx.rollback().await?;
            return Err(group_not_found());
        }

        tx.commit().await?;

        repository.get(&id).await?.ok_or_else(group_not_found)
    }

    pub async fn set_hidden(&self, id: &str, hidden: bool) -> Result<WriterWorkGroup, AppError> {
        let id = normalize_id(id)?;
        let repository = WriterWorkGroupRepository::new(self.pool);

        if repository.get(&id).await?.is_none() {
            return Err(group_not_found());
        }

        let now = Utc::now().to_rfc3339();
        let hidden_at = if hidden { Some(now.as_str()) } else { None };
        let mut tx = self.pool.begin().await?;

        if !WriterWorkGroupRepository::set_hidden_in(&mut tx, &id, hidden_at, &now).await? {
            tx.rollback().await?;
            return Err(group_not_found());
        }

        tx.commit().await?;

        repository.get(&id).await?.ok_or_else(group_not_found)
    }

    /// 解散分组：删除分组行，作品的 group_id 由外键置空，不删除作品。
    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        WriterWorkGroupRepository::clear_works_in(&mut tx, &id, &now).await?;

        if !WriterWorkGroupRepository::delete_in(&mut tx, &id).await? {
            tx.rollback().await?;
            return Err(group_not_found());
        }

        tx.commit().await?;
        Ok(())
    }
}

fn normalize_id(id: &str) -> Result<String, AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > 64 {
        return Err(invalid("分组 ID 非法"));
    }

    Ok(id.to_string())
}

fn normalize_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();

    if name.is_empty() {
        return Err(invalid("分组名称不能为空"));
    }

    if name.chars().count() > MAX_NAME_CHARS {
        return Err(invalid(format!("分组名称不能超过 {MAX_NAME_CHARS} 个字符")));
    }

    if name.chars().any(char::is_control) {
        return Err(invalid("分组名称包含控制字符"));
    }

    Ok(name.to_string())
}

fn group_not_found() -> AppError {
    AppError::business("WRITER_WORK_GROUP_NOT_FOUND", "作品分组不存在")
}

fn name_conflict() -> AppError {
    AppError::business("WRITER_WORK_GROUP_NAME_CONFLICT", "已存在同名作品分组")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_WORK_GROUP_INVALID_INPUT", message)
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

    #[tokio::test]
    async fn creates_renames_hides_and_dissolves_groups() {
        let pool = test_pool().await;
        let service = WriterWorkGroupService::new(&pool);

        let first = service.create("长篇").await.expect("create");
        let second = service.create("短篇").await.expect("create");
        assert_eq!(service.list(false).await.expect("list").len(), 2);

        let error = service.create(" 长篇 ").await.expect_err("duplicate");
        assert_eq!(error.code(), "WRITER_WORK_GROUP_NAME_CONFLICT");

        let renamed = service.rename(&first.id, "大长篇").await.expect("rename");
        assert_eq!(renamed.name, "大长篇");

        service.set_hidden(&first.id, true).await.expect("hide");
        assert_eq!(service.list(false).await.expect("visible").len(), 1);
        assert_eq!(service.list(true).await.expect("all").len(), 2);

        service.delete(&second.id).await.expect("dissolve");
        assert_eq!(service.list(true).await.expect("all").len(), 1);
        assert_eq!(service.list(true).await.expect("all")[0].id, first.id);
    }

    #[tokio::test]
    async fn rejects_blank_and_oversized_names() {
        let pool = test_pool().await;
        let service = WriterWorkGroupService::new(&pool);

        let error = service.create("   ").await.expect_err("blank");
        assert_eq!(error.code(), "WRITER_WORK_GROUP_INVALID_INPUT");

        let error = service.create(&"长".repeat(41)).await.expect_err("long");
        assert_eq!(error.code(), "WRITER_WORK_GROUP_INVALID_INPUT");
    }
}
