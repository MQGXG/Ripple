use chrono::Utc;
use sqlx::SqlitePool;

use crate::application::reader_background::READER_BACKGROUND_BOOK_PREFIX;
use crate::domain::reader_background::ReaderBackground;
use crate::error::AppError;
use crate::infrastructure::database::repositories::app_settings_repository::AppSettingsRepository;
use crate::infrastructure::database::repositories::book_file_repository::BookFileRepository;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

/// 删除书籍：先做软删除，再清理托管文件；文件删除失败写入待清理任务。
pub struct BookDeletionService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> BookDeletionService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let repository = BookRepository::new(self.pool);
        let book = repository.get(id).await?.ok_or_else(book_not_found)?;
        let files = BookFileRepository::new(self.pool).list_by_book(id).await?;
        let deleted_at = Utc::now().to_rfc3339();

        if !repository.soft_delete(id, &deleted_at).await? {
            return Err(book_not_found());
        }

        let storage = FileStorageService::new(self.storage.clone());
        let mut paths: Vec<String> = files.into_iter().map(|file| file.relative_path).collect();

        if let Some(cover) = book.cover_path {
            paths.push(cover);
        }

        for relative in paths {
            if let Ok(path) = self.storage.resolve_in_library(&relative) {
                let _ = storage
                    .remove_or_queue(self.pool, &path, "book_deleted")
                    .await;
            }
        }

        self.cleanup_background(id).await;

        Ok(())
    }

    /// 删除本书的背景设置与图片。背景清理失败不阻断书籍删除，避免留下半完成状态。
    async fn cleanup_background(&self, book_id: &str) {
        let key = format!("{READER_BACKGROUND_BOOK_PREFIX}{book_id}");
        let repository = AppSettingsRepository::new(self.pool);
        let settings = match repository.get(&key).await {
            Ok(value) => value.and_then(|raw| serde_json::from_str::<ReaderBackground>(&raw).ok()),
            Err(error) => {
                tracing::warn!(?error, "failed to read book background settings");
                None
            }
        };

        if let Some(settings) = settings {
            let storage = FileStorageService::new(self.storage.clone());

            for slot in settings.slots() {
                if let Some(relative) = slot.relative_path.as_deref() {
                    if let Ok(path) = self.storage.resolve_in_library(relative) {
                        let _ = storage
                            .remove_or_queue(self.pool, &path, "book_deleted")
                            .await;
                    }
                }
            }
        }

        if let Err(error) = repository.delete(&key).await {
            tracing::warn!(?error, "failed to delete book background settings");
        }
    }
}

fn book_not_found() -> AppError {
    AppError::business("BOOK_NOT_FOUND", "书籍不存在或已删除")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::book::{Book, BookFile};
    use crate::domain::reader_background::ReaderBackgroundSlot;
    use sqlx::sqlite::SqlitePoolOptions;
    use uuid::Uuid;

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-delete-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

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
    async fn soft_deletes_book_and_removes_managed_file() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let book_id = "book-1";
        let relative = format!("books/{book_id}/sample.epub");
        let target = layout.resolve_in_library(&relative).expect("path");
        std::fs::create_dir_all(target.parent().expect("parent")).expect("dir");
        std::fs::write(&target, b"epub").expect("file");

        let now = "2026-01-01T00:00:00Z".to_string();
        BookRepository::new(&pool)
            .create(&Book {
                id: book_id.to_string(),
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
                created_at: now.clone(),
                updated_at: now.clone(),
                deleted_at: None,
            })
            .await
            .expect("book");
        BookFileRepository::new(&pool)
            .create(&BookFile {
                id: "file-1".to_string(),
                book_id: book_id.to_string(),
                relative_path: relative.clone(),
                original_filename: "sample.epub".to_string(),
                file_format: "epub".to_string(),
                mime_type: Some("application/epub+zip".to_string()),
                file_size: 4,
                file_hash: "hash".to_string(),
                imported_at: now,
            })
            .await
            .expect("file");

        BookDeletionService::new(&pool, &layout)
            .delete(book_id)
            .await
            .expect("delete");

        assert!(BookRepository::new(&pool)
            .get(book_id)
            .await
            .expect("get")
            .is_none());
        assert!(!target.exists());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn removes_book_background_settings_and_images() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let book_id = "book-bg";
        let now = "2026-01-01T00:00:00Z".to_string();

        BookRepository::new(&pool)
            .create(&Book {
                id: book_id.to_string(),
                title: "观澜".to_string(),
                subtitle: None,
                authors_json: "[]".to_string(),
                publisher: None,
                published_at: None,
                language: None,
                description: None,
                cover_path: None,
                source_format: "txt".to_string(),
                is_favorite: false,
                group_id: None,
                created_at: now.clone(),
                updated_at: now.clone(),
                deleted_at: None,
            })
            .await
            .expect("book");

        let relative_light = format!("backgrounds/{book_id}-light.png");
        let relative_dark = format!("backgrounds/{book_id}-dark.png");

        for relative in [&relative_light, &relative_dark] {
            let target = layout.resolve_in_library(relative).expect("path");
            std::fs::create_dir_all(target.parent().expect("parent")).expect("dir");
            std::fs::write(&target, b"png").expect("file");
        }

        let key = format!("{READER_BACKGROUND_BOOK_PREFIX}{book_id}");
        let settings = ReaderBackground {
            enabled: true,
            light: ReaderBackgroundSlot {
                relative_path: Some(relative_light.clone()),
                ..ReaderBackgroundSlot::default()
            },
            dark: ReaderBackgroundSlot {
                relative_path: Some(relative_dark.clone()),
                ..ReaderBackgroundSlot::default()
            },
        };
        AppSettingsRepository::new(&pool)
            .set(&key, &serde_json::to_string(&settings).expect("json"), &now)
            .await
            .expect("settings");

        BookDeletionService::new(&pool, &layout)
            .delete(book_id)
            .await
            .expect("delete");

        assert!(AppSettingsRepository::new(&pool)
            .get(&key)
            .await
            .expect("get")
            .is_none());
        assert!(!layout
            .resolve_in_library(&relative_light)
            .expect("resolve")
            .exists());
        assert!(!layout
            .resolve_in_library(&relative_dark)
            .expect("resolve")
            .exists());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn deleting_missing_book_reports_not_found() {
        let layout = temp_layout();
        let pool = test_pool().await;

        let error = BookDeletionService::new(&pool, &layout)
            .delete("missing")
            .await
            .expect_err("missing");

        assert_eq!(error.code(), "BOOK_NOT_FOUND");
        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
