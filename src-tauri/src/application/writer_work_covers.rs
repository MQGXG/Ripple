use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::image_upload::validate_image_source;
use crate::domain::writer_work::WriterWork;
use crate::error::AppError;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

pub struct WriterWorkCoverService<'a> {
    pool: &'a SqlitePool,
    layout: &'a StorageLayout,
}

impl<'a> WriterWorkCoverService<'a> {
    pub fn new(pool: &'a SqlitePool, layout: &'a StorageLayout) -> Self {
        Self { pool, layout }
    }

    pub async fn set(&self, work_id: &str, source_path: &str) -> Result<WriterWork, AppError> {
        let repository = WriterWorkRepository::new(self.pool);
        let work = repository
            .get_active(work_id)
            .await?
            .ok_or_else(work_not_found)?;

        let image = validate_image_source(source_path).map_err(|error| invalid(error.message()))?;
        let relative = format!("covers/works/{}.{}", Uuid::new_v4(), image.extension);
        let storage = FileStorageService::new(self.layout.clone());

        storage
            .import_into_library(&image.path, &relative)
            .map_err(|_| invalid("复制封面失败"))?;

        let old = work.cover_path.clone();
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !WriterWorkRepository::set_cover_in(&mut tx, work_id, Some(&relative), &now).await? {
            tx.rollback().await?;
            remove_in_library(self.layout, &relative);
            return Err(work_not_found());
        }

        tx.commit().await?;

        if let Some(old) = old {
            if old != relative {
                remove_in_library(self.layout, &old);
            }
        }

        repository
            .get_active(work_id)
            .await?
            .ok_or_else(work_not_found)
    }

    pub async fn clear(&self, work_id: &str) -> Result<WriterWork, AppError> {
        let repository = WriterWorkRepository::new(self.pool);
        let work = repository
            .get_active(work_id)
            .await?
            .ok_or_else(work_not_found)?;
        let old = work.cover_path.clone();
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !WriterWorkRepository::set_cover_in(&mut tx, work_id, None, &now).await? {
            tx.rollback().await?;
            return Err(work_not_found());
        }

        tx.commit().await?;

        if let Some(old) = old {
            remove_in_library(self.layout, &old);
        }

        repository
            .get_active(work_id)
            .await?
            .ok_or_else(work_not_found)
    }
}

fn remove_in_library(layout: &StorageLayout, relative: &str) {
    if let Ok(path) = layout.resolve_in_library(relative) {
        let _ = std::fs::remove_file(path);
    }
}

fn work_not_found() -> AppError {
    AppError::business("WRITER_WORK_NOT_FOUND", "作品不存在或已删除")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_WORK_COVER_INVALID", message)
}
