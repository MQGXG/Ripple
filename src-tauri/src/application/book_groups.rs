use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::book::{BookGroup, BookGroupSummary};
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_group_repository::BookGroupRepository;
use crate::infrastructure::database::repositories::book_repository::BookRepository;

pub struct BookGroupService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookGroupService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self) -> Result<(Vec<BookGroupSummary>, i64), AppError> {
        let repository = BookGroupRepository::new(self.pool);
        let groups = repository.list().await?;
        let ungrouped = repository.ungrouped_count().await?;

        Ok((groups, ungrouped))
    }

    pub async fn create(&self, name: &str) -> Result<BookGroup, AppError> {
        let name = name.trim();

        if name.is_empty() {
            return Err(AppError::business(
                "BOOK_GROUP_INVALID_NAME",
                "分组名称不能为空",
            ));
        }

        let repository = BookGroupRepository::new(self.pool);

        if repository.name_exists(name, None).await? {
            return Err(AppError::business(
                "BOOK_GROUP_NAME_EXISTS",
                "已存在同名分组",
            ));
        }

        let now = Utc::now().to_rfc3339();
        let group = BookGroup {
            id: Uuid::new_v4().to_string(),
            name: name.to_string(),
            sort_order: repository.next_sort_order().await?,
            created_at: now.clone(),
            updated_at: now,
        };

        repository.create(&group).await?;

        Ok(group)
    }

    pub async fn rename(&self, id: &str, name: &str) -> Result<BookGroup, AppError> {
        let name = name.trim();

        if name.is_empty() {
            return Err(AppError::business(
                "BOOK_GROUP_INVALID_NAME",
                "分组名称不能为空",
            ));
        }

        let repository = BookGroupRepository::new(self.pool);

        if repository.name_exists(name, Some(id)).await? {
            return Err(AppError::business(
                "BOOK_GROUP_NAME_EXISTS",
                "已存在同名分组",
            ));
        }

        if !repository
            .rename(id, name, &Utc::now().to_rfc3339())
            .await?
        {
            return Err(book_group_not_found());
        }

        repository.get(id).await?.ok_or_else(book_group_not_found)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let repository = BookGroupRepository::new(self.pool);

        if repository.get(id).await?.is_none() {
            return Err(book_group_not_found());
        }

        BookRepository::new(self.pool).clear_group(id).await?;

        if !repository.delete(id).await? {
            return Err(book_group_not_found());
        }

        Ok(())
    }

    pub async fn assign(&self, book_id: &str, group_id: Option<&str>) -> Result<(), AppError> {
        if let Some(group_id) = group_id {
            if BookGroupRepository::new(self.pool)
                .get(group_id)
                .await?
                .is_none()
            {
                return Err(book_group_not_found());
            }
        }

        if !BookRepository::new(self.pool)
            .assign_group(book_id, group_id)
            .await?
        {
            return Err(AppError::business("BOOK_NOT_FOUND", "书籍不存在或已删除"));
        }

        Ok(())
    }
}

fn book_group_not_found() -> AppError {
    AppError::business("BOOK_GROUP_NOT_FOUND", "分组不存在或已删除")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::repositories::book_repository::BookRepository;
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

    async fn seed_book(pool: &SqlitePool, id: &str) {
        BookRepository::new(pool)
            .create(&crate::domain::book::Book {
                id: id.to_string(),
                title: "观澜".to_string(),
                subtitle: None,
                authors_json: "[]".to_string(),
                publisher: None,
                published_at: None,
                language: None,
                description: None,
                cover_path: None,
                source_format: "epub".to_string(),
                is_favorite: false,
                group_id: None,
                created_at: "2026-01-01T00:00:00Z".to_string(),
                updated_at: "2026-01-01T00:00:00Z".to_string(),
                deleted_at: None,
            })
            .await
            .expect("seed book");
    }

    #[tokio::test]
    async fn creates_assigns_renames_and_deletes_groups() {
        let pool = test_pool().await;
        seed_book(&pool, "book-1").await;
        let service = BookGroupService::new(&pool);

        let group = service.create("待读").await.expect("create group");
        let (groups, ungrouped) = service.list().await.expect("list groups");
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].group.name, "待读");
        assert_eq!(groups[0].book_count, 0);
        assert_eq!(ungrouped, 1);

        service
            .assign("book-1", Some(&group.id))
            .await
            .expect("assign");
        let (groups, ungrouped) = service.list().await.expect("list groups");
        assert_eq!(groups[0].book_count, 1);
        assert_eq!(ungrouped, 0);

        let renamed = service.rename(&group.id, "在读").await.expect("rename");
        assert_eq!(renamed.name, "在读");

        service.delete(&group.id).await.expect("delete");
        let (groups, ungrouped) = service.list().await.expect("list groups");
        assert!(groups.is_empty());
        assert_eq!(ungrouped, 1);

        let book = BookRepository::new(&pool)
            .get("book-1")
            .await
            .expect("get")
            .expect("book");
        assert!(book.group_id.is_none());
    }

    #[tokio::test]
    async fn rejects_duplicate_and_blank_group_names() {
        let pool = test_pool().await;
        let service = BookGroupService::new(&pool);

        service.create("待读").await.expect("create");
        assert!(service.create("待读").await.is_err());
        assert!(service.create("   ").await.is_err());
    }
}
