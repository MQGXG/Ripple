use chrono::Utc;
use sqlx::SqlitePool;
use std::collections::HashSet;
use uuid::Uuid;

use crate::domain::writer_work::{WriterWork, WriterWorkSummary};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_asset_repository::DocumentAssetRepository;
use crate::infrastructure::database::repositories::document_folder_repository::DocumentFolderRepository;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::database::repositories::writer_work_group_repository::WriterWorkGroupRepository;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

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

#[derive(Debug, Clone)]
pub struct DeskOrderItem {
    pub kind: String,
    pub id: String,
}

pub struct WriterWorkService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WriterWorkService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        include_deleted: bool,
        include_hidden: bool,
    ) -> Result<Vec<WriterWorkSummary>, AppError> {
        WriterWorkRepository::new(self.pool)
            .list(include_deleted, include_hidden)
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
            group_id: None,
            sort_order: repository.next_sort_order().await?,
            hidden_at: None,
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

    pub async fn set_hidden(&self, id: &str, hidden: bool) -> Result<WriterWorkSummary, AppError> {
        let id = normalize_id(id)?;
        let repository = WriterWorkRepository::new(self.pool);

        if repository.get_active(&id).await?.is_none() {
            return Err(work_not_found());
        }

        let now = Utc::now().to_rfc3339();
        let hidden_at = if hidden { Some(now.as_str()) } else { None };
        let mut tx = self.pool.begin().await?;

        if !WriterWorkRepository::set_hidden_in(&mut tx, &id, hidden_at, &now).await? {
            tx.rollback().await?;
            return Err(work_not_found());
        }

        tx.commit().await?;

        repository
            .get_summary(&id)
            .await?
            .ok_or_else(work_not_found)
    }

    pub async fn move_to_group(
        &self,
        id: &str,
        group_id: Option<String>,
    ) -> Result<WriterWorkSummary, AppError> {
        let id = normalize_id(id)?;
        let group_id = normalize_optional_id(group_id, "分组 ID")?;
        let repository = WriterWorkRepository::new(self.pool);

        if repository.get_active(&id).await?.is_none() {
            return Err(work_not_found());
        }

        if let Some(group_id) = group_id.as_deref() {
            if WriterWorkGroupRepository::new(self.pool)
                .get(group_id)
                .await?
                .is_none()
            {
                return Err(AppError::business(
                    "WRITER_WORK_GROUP_NOT_FOUND",
                    "作品分组不存在",
                ));
            }
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !WriterWorkRepository::set_group_in(&mut tx, &id, group_id.as_deref(), &now).await? {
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

    /// 彻底删除回收站中的作品：章节、版本、资源、卷与作品行，并清理文件。
    pub async fn purge(&self, id: &str, storage: &StorageLayout) -> Result<(), AppError> {
        let id = normalize_id(id)?;
        let repository = WriterWorkRepository::new(self.pool);
        let work = repository.get(&id).await?.ok_or_else(work_not_found)?;

        if work.deleted_at.is_none() {
            return Err(invalid("请先将作品移入回收站"));
        }

        let assets = DocumentAssetRepository::new(self.pool)
            .list_by_work(&id)
            .await?;
        let mut tx = self.pool.begin().await?;

        DocumentRepository::delete_by_work_in(&mut tx, &id).await?;
        DocumentFolderRepository::delete_by_work_in(&mut tx, &id).await?;

        if !WriterWorkRepository::hard_delete_in(&mut tx, &id).await? {
            tx.rollback().await?;
            return Err(work_not_found());
        }

        tx.commit().await?;

        let asset_repository = DocumentAssetRepository::new(self.pool);
        let storage_service = FileStorageService::new(storage.clone());

        for asset in assets {
            let remaining = match asset_repository.count_by_path(&asset.relative_path).await {
                Ok(count) => count,
                Err(error) => {
                    tracing::warn!(?error, path = %asset.relative_path, "failed to count work asset references");
                    continue;
                }
            };

            if remaining > 0 {
                continue;
            }

            match storage.resolve_in_library(&asset.relative_path) {
                Ok(path) => {
                    if let Err(error) = storage_service
                        .remove_or_queue(self.pool, &path, "writer_work_purged")
                        .await
                    {
                        tracing::warn!(?error, path = %asset.relative_path, "failed to queue work asset cleanup");
                    }
                }
                Err(error) => {
                    tracing::warn!(?error, path = %asset.relative_path, "invalid work asset path");
                }
            }
        }

        if let Some(cover) = work.cover_path {
            match storage.resolve_in_library(&cover) {
                Ok(path) => {
                    if let Err(error) = storage_service
                        .remove_or_queue(self.pool, &path, "writer_work_cover_purged")
                        .await
                    {
                        tracing::warn!(?error, path = %cover, "failed to queue work cover cleanup");
                    }
                }
                Err(error) => {
                    tracing::warn!(?error, path = %cover, "invalid work cover path");
                }
            }
        }

        Ok(())
    }

    /// 保存作品与分组在码字台的混合顺序；索引从 0 开始。
    pub async fn reorder(&self, items: Vec<DeskOrderItem>) -> Result<(), AppError> {
        if items.is_empty() {
            return Ok(());
        }

        let mut seen = HashSet::new();
        for item in &items {
            if !matches!(item.kind.as_str(), "work" | "group") {
                return Err(invalid("排序项类型非法"));
            }

            if !seen.insert((item.kind.clone(), item.id.clone())) {
                return Err(invalid("排序项重复"));
            }
        }

        let mut tx = self.pool.begin().await?;

        for (index, item) in items.iter().enumerate() {
            let order_index = index as i64;
            let updated = match item.kind.as_str() {
                "work" => {
                    WriterWorkRepository::set_order_in(&mut tx, &item.id, order_index).await?
                }
                "group" => {
                    WriterWorkGroupRepository::set_order_in(&mut tx, &item.id, order_index).await?
                }
                _ => false,
            };

            if !updated {
                tx.rollback().await?;
                return Err(AppError::business(
                    "WRITER_DESK_ORDER_INVALID",
                    "排序项已不存在，请刷新后重试",
                ));
            }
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

fn normalize_optional_id(id: Option<String>, field: &str) -> Result<Option<String>, AppError> {
    let Some(id) = id else {
        return Ok(None);
    };

    let id = id.trim();

    if id.is_empty() {
        return Ok(None);
    }

    if id.chars().count() > 64 {
        return Err(invalid(format!("{field} 非法")));
    }

    Ok(Some(id.to_string()))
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
    use crate::application::document_folders::{CreateDocumentFolderInput, DocumentFolderService};
    use crate::application::documents::{CreateDocumentInput, DocumentService};
    use crate::application::writer_work_covers::WriterWorkCoverService;
    use crate::application::writer_work_groups::WriterWorkGroupService;
    use crate::infrastructure::database::repositories::document_asset_repository::DocumentAssetRepository;
    use crate::infrastructure::filesystem::layout::StorageLayout;
    use serde_json::json;
    use sqlx::sqlite::SqlitePoolOptions;
    use std::fs;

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

        let works = service.list(false, false).await.expect("list");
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
        assert_eq!(service.list(false, false).await.expect("active").len(), 1);
        assert_eq!(service.list(true, false).await.expect("deleted").len(), 1);

        let restored = service.restore(&second.work.id).await.expect("restore");
        assert_eq!(restored.work.title, "第二本");
        assert_eq!(service.list(false, false).await.expect("active").len(), 2);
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

    #[tokio::test]
    async fn reorders_works_and_groups_in_shared_order() {
        let pool = test_pool().await;
        let service = WriterWorkService::new(&pool);
        let group_service = WriterWorkGroupService::new(&pool);

        let first = service
            .create(CreateWriterWorkInput {
                title: "甲".to_string(),
                author: None,
                description: None,
            })
            .await
            .expect("work 1");
        let second = service
            .create(CreateWriterWorkInput {
                title: "乙".to_string(),
                author: None,
                description: None,
            })
            .await
            .expect("work 2");
        let group = group_service.create("分组").await.expect("group");

        service
            .reorder(vec![
                DeskOrderItem {
                    kind: "group".to_string(),
                    id: group.id.clone(),
                },
                DeskOrderItem {
                    kind: "work".to_string(),
                    id: second.work.id.clone(),
                },
                DeskOrderItem {
                    kind: "work".to_string(),
                    id: first.work.id.clone(),
                },
            ])
            .await
            .expect("reorder");

        assert_eq!(
            WriterWorkGroupRepository::new(&pool)
                .get(&group.id)
                .await
                .expect("group")
                .expect("group row")
                .sort_order,
            0
        );
        assert_eq!(
            WriterWorkRepository::new(&pool)
                .get(&second.work.id)
                .await
                .expect("work")
                .expect("work row")
                .sort_order,
            1
        );
        assert_eq!(
            WriterWorkRepository::new(&pool)
                .get(&first.work.id)
                .await
                .expect("work")
                .expect("work row")
                .sort_order,
            2
        );

        let error = service
            .reorder(vec![
                DeskOrderItem {
                    kind: "work".to_string(),
                    id: first.work.id.clone(),
                },
                DeskOrderItem {
                    kind: "work".to_string(),
                    id: first.work.id.clone(),
                },
            ])
            .await
            .expect_err("duplicate");
        assert_eq!(error.code(), "WRITER_WORK_INVALID_INPUT");
    }

    #[tokio::test]
    async fn purges_deleted_work_with_chapters_assets_and_cover() {
        let pool = test_pool().await;
        let layout = StorageLayout::create(
            &std::env::temp_dir().join(format!("ripple-work-purge-{}", Uuid::new_v4())),
        )
        .expect("layout");
        let service = WriterWorkService::new(&pool);

        let created = service
            .create(CreateWriterWorkInput {
                title: "待删除作品".to_string(),
                author: None,
                description: None,
            })
            .await
            .expect("work");
        let work_id = created.work.id.clone();

        let folder = DocumentFolderService::new(&pool)
            .create(CreateDocumentFolderInput {
                work_id: Some(work_id.clone()),
                name: "第一卷".to_string(),
                parent_id: None,
            })
            .await
            .expect("folder");

        let document = DocumentService::new(&pool)
            .create(CreateDocumentInput {
                work_id: Some(work_id.clone()),
                title: Some("第一章".to_string()),
                folder_id: Some(folder.id.clone()),
                content_json: Some(json!({
                    "type": "doc",
                    "content": [{
                        "type": "paragraph",
                        "content": [{ "type": "text", "text": "正文" }]
                    }]
                })),
            })
            .await
            .expect("document");

        let asset_relative = "attachments/work-purge.png";
        let asset_path = layout
            .resolve_in_library(asset_relative)
            .expect("asset path");
        fs::create_dir_all(asset_path.parent().expect("parent")).expect("asset dir");
        fs::write(&asset_path, b"png").expect("asset file");
        DocumentAssetRepository::new(&pool)
            .create(&crate::domain::document::DocumentAsset {
                id: "asset-purge".to_string(),
                document_id: document.id.clone(),
                relative_path: asset_relative.to_string(),
                mime_type: Some("image/png".to_string()),
                created_at: "2026-01-01T00:00:00Z".to_string(),
            })
            .await
            .expect("asset");

        let cover_source = layout.root.join("cover.png");
        fs::write(
            &cover_source,
            [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0],
        )
        .expect("cover source");
        let with_cover = WriterWorkCoverService::new(&pool, &layout)
            .set(&work_id, &cover_source.to_string_lossy())
            .await
            .expect("cover");
        let cover_relative = with_cover.cover_path.expect("cover path");
        let cover_path = layout
            .resolve_in_library(&cover_relative)
            .expect("cover target");

        let error = service
            .purge(&work_id, &layout)
            .await
            .expect_err("active purge");
        assert_eq!(error.code(), "WRITER_WORK_INVALID_INPUT");

        service.delete(&work_id).await.expect("soft delete");
        service.purge(&work_id, &layout).await.expect("purge");

        assert!(service.list(true, true).await.expect("works").is_empty());
        let (documents,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM documents WHERE work_id = ?")
                .bind(&work_id)
                .fetch_one(&pool)
                .await
                .expect("documents");
        assert_eq!(documents, 0);
        let (folders,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM document_folders WHERE work_id = ?")
                .bind(&work_id)
                .fetch_one(&pool)
                .await
                .expect("folders");
        assert_eq!(folders, 0);
        let (assets,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM document_assets")
            .fetch_one(&pool)
            .await
            .expect("assets");
        assert_eq!(assets, 0);
        assert!(!asset_path.exists());
        assert!(!cover_path.exists());

        let _ = fs::remove_dir_all(&layout.root);
    }
}
