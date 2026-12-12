use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::image_upload::validate_image_source;
use crate::error::AppError;
use crate::infrastructure::database::repositories::app_settings_repository::AppSettingsRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

/// 应用整体背景图设置；图片托管在 `library/backgrounds/`，这里只保存相对路径。
pub const APPEARANCE_BACKGROUND_SETTINGS_KEY: &str = "ui.appearance.background";

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AppearanceBackground {
    pub relative_path: Option<String>,
}

pub struct AppearanceBackgroundService<'a> {
    pool: &'a SqlitePool,
    layout: &'a StorageLayout,
}

impl<'a> AppearanceBackgroundService<'a> {
    pub fn new(pool: &'a SqlitePool, layout: &'a StorageLayout) -> Self {
        Self { pool, layout }
    }

    pub async fn get(&self) -> Result<AppearanceBackground, AppError> {
        let stored = self.read().await?;

        Ok(self.prune(stored))
    }

    pub async fn set_image(&self, source_path: &str) -> Result<AppearanceBackground, AppError> {
        let image = validate_image_source(source_path).map_err(|error| invalid(error.message()))?;
        let relative = format!(
            "backgrounds/appearance-{}.{}",
            Uuid::new_v4(),
            image.extension
        );
        let storage = FileStorageService::new(self.layout.clone());

        storage
            .import_into_library(&image.path, &relative)
            .map_err(|_| invalid("复制背景图失败"))?;

        let previous = self.get().await?;
        let next = AppearanceBackground {
            relative_path: Some(relative.clone()),
        };

        if let Err(error) = self.persist(&next).await {
            if let Ok(path) = self.layout.resolve_in_library(&relative) {
                let _ = storage
                    .remove_or_queue(self.pool, &path, "appearance_background_import_failed")
                    .await;
            }

            return Err(error);
        }

        if let Some(old) = previous.relative_path {
            if old != relative {
                self.remove_file(&old).await;
            }
        }

        Ok(next)
    }

    pub async fn clear_image(&self) -> Result<AppearanceBackground, AppError> {
        let previous = self.get().await?;

        AppSettingsRepository::new(self.pool)
            .delete(APPEARANCE_BACKGROUND_SETTINGS_KEY)
            .await?;

        if let Some(old) = previous.relative_path {
            self.remove_file(&old).await;
        }

        Ok(AppearanceBackground::default())
    }

    async fn read(&self) -> Result<AppearanceBackground, AppError> {
        let raw = AppSettingsRepository::new(self.pool)
            .get(APPEARANCE_BACKGROUND_SETTINGS_KEY)
            .await?;

        Ok(raw
            .and_then(|value| serde_json::from_str::<AppearanceBackground>(&value).ok())
            .unwrap_or_default())
    }

    fn prune(&self, mut background: AppearanceBackground) -> AppearanceBackground {
        if let Some(relative) = background.relative_path.as_deref() {
            let exists = self
                .layout
                .resolve_in_library(relative)
                .map(|path| path.is_file())
                .unwrap_or(false);

            if !exists {
                background.relative_path = None;
            }
        }

        background
    }

    async fn persist(&self, background: &AppearanceBackground) -> Result<(), AppError> {
        let value = serde_json::to_string(background).map_err(|_| invalid("背景设置序列化失败"))?;

        AppSettingsRepository::new(self.pool)
            .set(
                APPEARANCE_BACKGROUND_SETTINGS_KEY,
                &value,
                &Utc::now().to_rfc3339(),
            )
            .await
    }

    async fn remove_file(&self, relative: &str) {
        if let Ok(path) = self.layout.resolve_in_library(relative) {
            let storage = FileStorageService::new(self.layout.clone());
            let _ = storage
                .remove_or_queue(self.pool, &path, "appearance_background_replaced")
                .await;
        }
    }
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("APPEARANCE_BACKGROUND_INVALID", message)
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

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-appearance-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    fn write_png(path: &std::path::Path) {
        let mut bytes = vec![0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
        bytes.extend_from_slice(&[0u8; 32]);
        std::fs::write(path, bytes).expect("png");
    }

    #[tokio::test]
    async fn imports_replaces_and_clears_image() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = AppearanceBackgroundService::new(&pool, &layout);
        let source = layout.root.join("wallpaper.png");
        write_png(&source);
        let path = source.to_string_lossy().to_string();

        let defaults = service.get().await.expect("defaults");
        assert!(defaults.relative_path.is_none());

        let saved = service.set_image(&path).await.expect("set image");
        let first = saved.relative_path.clone().expect("relative path");
        assert!(first.starts_with("backgrounds/appearance-"));
        let first_path = layout.resolve_in_library(&first).expect("resolve");
        assert!(first_path.is_file());
        assert!(first_path.starts_with(&layout.backgrounds_dir));

        let replaced = service.set_image(&path).await.expect("replace image");
        let second = replaced.relative_path.clone().expect("relative path");
        assert_ne!(first, second);
        assert!(!first_path.exists());

        let cleared = service.clear_image().await.expect("clear image");
        assert!(cleared.relative_path.is_none());
        assert!(!layout
            .resolve_in_library(&second)
            .expect("resolve")
            .exists());

        let stored = service.get().await.expect("after clear");
        assert!(stored.relative_path.is_none());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn rejects_invalid_image_and_missing_path() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = AppearanceBackgroundService::new(&pool, &layout);

        let text = layout.root.join("not-image.png");
        std::fs::write(&text, b"hello").expect("write");
        let error = service
            .set_image(&text.to_string_lossy())
            .await
            .expect_err("invalid image");
        assert_eq!(error.code(), "APPEARANCE_BACKGROUND_INVALID");

        let error = service
            .set_image("missing.png")
            .await
            .expect_err("missing file");
        assert_eq!(error.code(), "APPEARANCE_BACKGROUND_INVALID");

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn prunes_missing_image_path_on_load() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = AppearanceBackgroundService::new(&pool, &layout);

        service
            .persist(&AppearanceBackground {
                relative_path: Some("backgrounds/missing.png".to_string()),
            })
            .await
            .expect("persist");

        let loaded = service.get().await.expect("load");
        assert!(loaded.relative_path.is_none());

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
