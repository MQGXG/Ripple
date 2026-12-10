use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::document::{DocumentFolder, DocumentFolderSummary};
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_folder_repository::DocumentFolderRepository;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;

const MAX_FOLDER_NAME_CHARS: usize = 100;
const MAX_FOLDER_DEPTH: i64 = 3;

pub struct CreateDocumentFolderInput {
    pub work_id: Option<String>,
    pub name: String,
    pub parent_id: Option<String>,
}

pub struct RenameDocumentFolderInput {
    pub id: String,
    pub name: String,
}

pub struct DocumentFolderService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentFolderService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        work_id: Option<String>,
    ) -> Result<Vec<DocumentFolderSummary>, AppError> {
        let work_id = normalize_optional_id(work_id, "作品 ID")?;
        DocumentFolderRepository::new(self.pool)
            .list(work_id.as_deref())
            .await
    }

    pub async fn create(
        &self,
        input: CreateDocumentFolderInput,
    ) -> Result<DocumentFolder, AppError> {
        let name = normalize_name(&input.name)?;
        let work_id = normalize_optional_id(input.work_id, "作品 ID")?;
        let parent_id = normalize_optional_id(input.parent_id, "父文件夹 ID")?;
        let repository = DocumentFolderRepository::new(self.pool);

        if let Some(work_id) = work_id.as_deref() {
            if WriterWorkRepository::new(self.pool)
                .get_active(work_id)
                .await?
                .is_none()
            {
                return Err(AppError::business(
                    "WRITER_WORK_NOT_FOUND",
                    "作品不存在或已删除",
                ));
            }
        }

        if let Some(parent_id) = parent_id.as_deref() {
            let parent = repository
                .get(parent_id)
                .await?
                .ok_or_else(folder_not_found)?;

            if parent.work_id != work_id {
                return Err(invalid("父文件夹不属于当前作品"));
            }

            if repository.depth(parent_id).await? >= MAX_FOLDER_DEPTH {
                return Err(invalid(format!("文件夹最多 {MAX_FOLDER_DEPTH} 层")));
            }
        }

        if repository
            .name_exists(work_id.as_deref(), parent_id.as_deref(), &name, None)
            .await?
        {
            return Err(name_conflict());
        }

        let now = Utc::now().to_rfc3339();
        let folder = DocumentFolder {
            id: Uuid::new_v4().to_string(),
            work_id: work_id.clone(),
            parent_id: parent_id.clone(),
            name,
            sort_order: repository
                .next_sort_order(work_id.as_deref(), parent_id.as_deref())
                .await?,
            created_at: now.clone(),
            updated_at: now,
        };

        let mut tx = self.pool.begin().await?;
        DocumentFolderRepository::create_in(&mut tx, &folder).await?;
        tx.commit().await?;

        Ok(folder)
    }

    pub async fn rename(
        &self,
        input: RenameDocumentFolderInput,
    ) -> Result<DocumentFolderSummary, AppError> {
        let id = normalize_id(&input.id)?;
        let name = normalize_name(&input.name)?;
        let repository = DocumentFolderRepository::new(self.pool);
        let folder = repository.get(&id).await?.ok_or_else(folder_not_found)?;

        if repository
            .name_exists(
                folder.work_id.as_deref(),
                folder.parent_id.as_deref(),
                &name,
                Some(&id),
            )
            .await?
        {
            return Err(name_conflict());
        }

        let mut tx = self.pool.begin().await?;
        if !DocumentFolderRepository::rename_in(&mut tx, &id, &name, &Utc::now().to_rfc3339())
            .await?
        {
            tx.rollback().await?;
            return Err(folder_not_found());
        }
        tx.commit().await?;

        repository
            .get_summary(&id)
            .await?
            .ok_or_else(folder_not_found)
    }

    /// 删除文件夹及其子树；文档移动到未分组，返回移动的文档数。
    pub async fn delete(&self, id: &str) -> Result<i64, AppError> {
        let id = normalize_id(id)?;
        let repository = DocumentFolderRepository::new(self.pool);

        if repository.get(&id).await?.is_none() {
            return Err(folder_not_found());
        }

        let mut tx = self.pool.begin().await?;
        let moved = DocumentFolderRepository::delete_with_documents_in(&mut tx, &id).await?;
        tx.commit().await?;

        moved.ok_or_else(folder_not_found)
    }
}

fn normalize_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();

    if name.is_empty() {
        return Err(invalid("文件夹名称不能为空"));
    }

    if name.chars().count() > MAX_FOLDER_NAME_CHARS {
        return Err(invalid(format!(
            "文件夹名称不能超过 {MAX_FOLDER_NAME_CHARS} 个字符"
        )));
    }

    if name.chars().any(char::is_control) {
        return Err(invalid("文件夹名称包含控制字符"));
    }

    Ok(name.to_string())
}

fn normalize_id(id: &str) -> Result<String, AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > 64 {
        return Err(invalid("文件夹 ID 非法"));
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

fn folder_not_found() -> AppError {
    AppError::business("DOCUMENT_FOLDER_NOT_FOUND", "文档文件夹不存在")
}

fn name_conflict() -> AppError {
    AppError::business(
        "DOCUMENT_FOLDER_NAME_CONFLICT",
        "同一父级下已存在同名文件夹",
    )
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_FOLDER_INVALID_INPUT", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document::{Document, EMPTY_DOCUMENT_JSON};
    use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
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

    async fn create_folder(
        service: &DocumentFolderService<'_>,
        name: &str,
        parent_id: Option<&str>,
    ) -> DocumentFolder {
        service
            .create(CreateDocumentFolderInput {
                work_id: None,
                name: name.to_string(),
                parent_id: parent_id.map(str::to_string),
            })
            .await
            .expect("create folder")
    }

    async fn seed_document(pool: &SqlitePool, id: &str, folder_id: &str) {
        DocumentRepository::new(pool)
            .create(&Document {
                id: id.to_string(),
                work_id: None,
                folder_id: Some(folder_id.to_string()),
                title: "文档".to_string(),
                content_json: EMPTY_DOCUMENT_JSON.to_string(),
                content_text: String::new(),
                word_count: 0,
                revision: 0,
                sort_order: 0,
                created_at: "2026-01-01T00:00:00Z".to_string(),
                updated_at: "2026-01-01T00:00:00Z".to_string(),
                deleted_at: None,
            })
            .await
            .expect("seed document");
    }

    #[tokio::test]
    async fn creates_nested_folders_and_rejects_duplicates_and_depth() {
        let pool = test_pool().await;
        let service = DocumentFolderService::new(&pool);

        let root = create_folder(&service, "写作", None).await;
        let child = create_folder(&service, "长篇", Some(&root.id)).await;
        let grandchild = create_folder(&service, "第一卷", Some(&child.id)).await;

        let error = service
            .create(CreateDocumentFolderInput {
                work_id: None,
                name: "更深".to_string(),
                parent_id: Some(grandchild.id.clone()),
            })
            .await
            .expect_err("depth limit");
        assert_eq!(error.code(), "DOCUMENT_FOLDER_INVALID_INPUT");

        let error = service
            .create(CreateDocumentFolderInput {
                work_id: None,
                name: "  长篇  ".to_string(),
                parent_id: Some(root.id.clone()),
            })
            .await
            .expect_err("duplicate");
        assert_eq!(error.code(), "DOCUMENT_FOLDER_NAME_CONFLICT");

        let list = service.list(None).await.expect("list");
        assert_eq!(list.len(), 3);
        assert_eq!(
            list.iter()
                .find(|item| item.folder.id == root.id)
                .expect("root")
                .document_count,
            0
        );
    }

    #[tokio::test]
    async fn renames_and_deletes_subtree_moving_documents_to_ungrouped() {
        let pool = test_pool().await;
        let service = DocumentFolderService::new(&pool);

        let root = create_folder(&service, "写作", None).await;
        let child = create_folder(&service, "长篇", Some(&root.id)).await;
        seed_document(&pool, "doc-1", &root.id).await;
        seed_document(&pool, "doc-2", &child.id).await;

        let renamed = service
            .rename(RenameDocumentFolderInput {
                id: root.id.clone(),
                name: "新名字".to_string(),
            })
            .await
            .expect("rename");
        assert_eq!(renamed.folder.name, "新名字");

        let moved = service.delete(&root.id).await.expect("delete");
        assert_eq!(moved, 2);
        assert!(service.list(None).await.expect("list").is_empty());

        let documents = DocumentRepository::new(&pool)
            .list(
                None,
                crate::infrastructure::database::repositories::document_repository::DocumentFolderFilter::All,
                crate::domain::document::DocumentStatus::Active,
                None,
                None,
                10,
            )
            .await
            .expect("documents");
        assert_eq!(documents.len(), 2);
        assert!(documents
            .iter()
            .all(|document| document.folder_id.is_none()));
    }

    #[tokio::test]
    async fn rejects_blank_name_and_missing_folder() {
        let pool = test_pool().await;
        let service = DocumentFolderService::new(&pool);

        let error = service
            .create(CreateDocumentFolderInput {
                work_id: None,
                name: "   ".to_string(),
                parent_id: None,
            })
            .await
            .expect_err("blank");
        assert_eq!(error.code(), "DOCUMENT_FOLDER_INVALID_INPUT");

        let error = service.delete("missing").await.expect_err("missing");
        assert_eq!(error.code(), "DOCUMENT_FOLDER_NOT_FOUND");
    }
}
