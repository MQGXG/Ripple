use chrono::Utc;
use sqlx::SqlitePool;

use crate::application::reader_background::READER_BACKGROUND_BOOK_PREFIX;
use crate::domain::book::DeletedBook;
use crate::domain::reader_background::ReaderBackground;
use crate::error::AppError;
use crate::infrastructure::database::repositories::app_settings_repository::AppSettingsRepository;
use crate::infrastructure::database::repositories::book_file_repository::BookFileRepository;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

/// 书库删除与回收站。
///
/// 删除只做软删除并保留托管文件；恢复清空 `deleted_at`；
/// 彻底删除才移除文件、背景与书籍记录。
pub struct BookDeletionService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> BookDeletionService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    /// 移入回收站：只写 `deleted_at`，不删除文件，便于恢复。
    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let repository = BookRepository::new(self.pool);
        repository.get(id).await?.ok_or_else(book_not_found)?;
        let deleted_at = Utc::now().to_rfc3339();

        if !repository.soft_delete(id, &deleted_at).await? {
            return Err(book_not_found());
        }

        Ok(())
    }

    pub async fn list_deleted(&self) -> Result<Vec<DeletedBook>, AppError> {
        BookRepository::new(self.pool).list_deleted().await
    }

    /// 从回收站恢复。托管文件缺失时拒绝恢复，避免恢复出打不开的书。
    pub async fn restore(&self, id: &str) -> Result<(), AppError> {
        let repository = BookRepository::new(self.pool);
        let book = repository.get_any(id).await?.ok_or_else(book_not_found)?;

        if book.deleted_at.is_none() {
            return Err(AppError::business(
                "BOOK_NOT_IN_TRASH",
                "这本书不在回收站中",
            ));
        }

        let files = BookFileRepository::new(self.pool).list_by_book(id).await?;
        let has_file = files.iter().any(|file| {
            self.storage
                .resolve_in_library(&file.relative_path)
                .map(|path| path.is_file())
                .unwrap_or(false)
        });

        if !has_file {
            return Err(AppError::business(
                "BOOK_FILE_MISSING",
                "托管文件已缺失，无法恢复，只能彻底删除",
            ));
        }

        if !repository.restore(id, &Utc::now().to_rfc3339()).await? {
            return Err(book_not_found());
        }

        Ok(())
    }

    /// 彻底删除：移除托管文件、封面、阅读背景与书籍记录。
    pub async fn purge(&self, id: &str) -> Result<(), AppError> {
        let repository = BookRepository::new(self.pool);
        let book = repository.get_any(id).await?.ok_or_else(book_not_found)?;

        if book.deleted_at.is_none() {
            return Err(AppError::business(
                "BOOK_NOT_IN_TRASH",
                "只能彻底删除回收站中的书",
            ));
        }

        let files = BookFileRepository::new(self.pool).list_by_book(id).await?;
        let storage = FileStorageService::new(self.storage.clone());
        let mut paths: Vec<String> = files.into_iter().map(|file| file.relative_path).collect();

        if let Some(cover) = book.cover_path {
            paths.push(cover);
        }

        for relative in paths {
            if let Ok(path) = self.storage.resolve_in_library(&relative) {
                let _ = storage
                    .remove_or_queue(self.pool, &path, "book_purged")
                    .await;
            }
        }

        self.cleanup_background(id).await;

        if !repository.delete_permanently(id).await? {
            return Err(book_not_found());
        }

        Ok(())
    }

    /// 清空回收站，返回成功彻底删除的数量。
    pub async fn purge_all(&self) -> Result<usize, AppError> {
        let books = BookRepository::new(self.pool).list_deleted().await?;
        let mut purged = 0;

        for book in books {
            if self.purge(&book.id).await.is_ok() {
                purged += 1;
            }
        }

        Ok(purged)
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
    async fn soft_deletes_keeps_file_and_restores() {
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

        let service = BookDeletionService::new(&pool, &layout);
        service.delete(book_id).await.expect("delete");

        assert!(BookRepository::new(&pool)
            .get(book_id)
            .await
            .expect("get")
            .is_none());
        assert!(target.exists());

        let deleted = service.list_deleted().await.expect("trash");
        assert_eq!(deleted.len(), 1);
        assert_eq!(deleted[0].title, "观澜");
        assert_eq!(deleted[0].file_size, 4);

        service.restore(book_id).await.expect("restore");

        assert!(BookRepository::new(&pool)
            .get(book_id)
            .await
            .expect("get")
            .is_some());
        assert!(target.exists());
        assert!(service.list_deleted().await.expect("trash").is_empty());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn purge_removes_file_background_and_record() {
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

        let service = BookDeletionService::new(&pool, &layout);
        service.delete(book_id).await.expect("delete");

        // 软删除只移入回收站，背景与图片保留。
        assert!(AppSettingsRepository::new(&pool)
            .get(&key)
            .await
            .expect("get")
            .is_some());
        assert!(layout
            .resolve_in_library(&relative_light)
            .expect("resolve")
            .exists());

        service.purge(book_id).await.expect("purge");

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
        assert!(BookRepository::new(&pool)
            .get_any(book_id)
            .await
            .expect("get")
            .is_none());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn restore_reports_missing_file() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let book_id = "book-missing";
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
                id: "file-missing".to_string(),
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

        let service = BookDeletionService::new(&pool, &layout);
        service.delete(book_id).await.expect("delete");
        std::fs::remove_file(&target).expect("remove file");

        let error = service.restore(book_id).await.expect_err("missing file");
        assert_eq!(error.code(), "BOOK_FILE_MISSING");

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
