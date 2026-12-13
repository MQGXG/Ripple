use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::image_upload::validate_image_source;
use crate::domain::writer_background::{
    WriterBackground, WriterBackgroundSide, WriterBackgroundSlot, WRITER_BACKGROUND_FILLS,
};
use crate::error::AppError;
use crate::infrastructure::database::repositories::app_settings_repository::AppSettingsRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

/// 码字台背景图设置；图片托管在 `library/backgrounds/`，这里只保存相对路径。
/// 与 `ui.appearance.background` 一样由专用命令维护，不进入 `settings_set` 白名单。
pub const WRITER_BACKGROUND_SETTINGS_KEY: &str = "ui.writer.background";

const MIN_OPACITY: f64 = 0.05;
const MAX_BLUR: f64 = 24.0;

pub struct WriterBackgroundService<'a> {
    pool: &'a SqlitePool,
    layout: &'a StorageLayout,
}

impl<'a> WriterBackgroundService<'a> {
    pub fn new(pool: &'a SqlitePool, layout: &'a StorageLayout) -> Self {
        Self { pool, layout }
    }

    pub async fn get(&self) -> Result<WriterBackground, AppError> {
        Ok(self.prune(self.read().await?.unwrap_or_default()))
    }

    pub async fn save(&self, settings: WriterBackground) -> Result<WriterBackground, AppError> {
        let next = normalize(settings);
        self.persist(&next).await?;
        self.get().await
    }

    pub async fn set_image(
        &self,
        side: WriterBackgroundSide,
        source_path: &str,
    ) -> Result<WriterBackground, AppError> {
        let image = validate_image_source(source_path).map_err(|error| invalid(error.message()))?;
        let relative = format!("backgrounds/writer-{}.{}", Uuid::new_v4(), image.extension);
        let storage = FileStorageService::new(self.layout.clone());

        storage
            .import_into_library(&image.path, &relative)
            .map_err(|_| invalid("复制背景图失败"))?;

        let mut pair = self.read().await?.unwrap_or_default();
        let old = pair.set_path(side, Some(relative.clone()));
        pair.enabled = true;
        let pair = normalize(pair);

        if let Err(error) = self.persist(&pair).await {
            if let Ok(path) = self.layout.resolve_in_library(&relative) {
                let _ = storage
                    .remove_or_queue(self.pool, &path, "writer_background_import_failed")
                    .await;
            }

            return Err(error);
        }

        if let Some(old) = old {
            self.remove_file(&old).await;
        }

        self.get().await
    }

    pub async fn clear_image(
        &self,
        side: WriterBackgroundSide,
    ) -> Result<WriterBackground, AppError> {
        let Some(mut pair) = self.read().await? else {
            return self.get().await;
        };

        let old = pair.set_path(side, None);
        pair.enabled = pair.enabled && pair.has_image();
        let pair = normalize(pair);
        self.persist(&pair).await?;

        if let Some(old) = old {
            self.remove_file(&old).await;
        }

        self.get().await
    }

    pub async fn reset(&self) -> Result<WriterBackground, AppError> {
        let pair = self.read().await?.unwrap_or_default();

        for slot in pair.slots() {
            if let Some(relative) = slot.relative_path.as_deref() {
                self.remove_file(relative).await;
            }
        }

        AppSettingsRepository::new(self.pool)
            .delete(WRITER_BACKGROUND_SETTINGS_KEY)
            .await?;
        self.get().await
    }

    async fn read(&self) -> Result<Option<WriterBackground>, AppError> {
        let raw = AppSettingsRepository::new(self.pool)
            .get(WRITER_BACKGROUND_SETTINGS_KEY)
            .await?;

        Ok(raw.and_then(|value| serde_json::from_str::<WriterBackground>(&value).ok()))
    }

    fn prune(&self, pair: WriterBackground) -> WriterBackground {
        let mut pair = normalize(pair);

        for side in [WriterBackgroundSide::Light, WriterBackgroundSide::Dark] {
            let relative = pair.slot(side).relative_path.clone();

            if let Some(relative) = relative.as_deref() {
                let exists = self
                    .layout
                    .resolve_in_library(relative)
                    .map(|path| path.is_file())
                    .unwrap_or(false);

                if !exists {
                    pair.set_path(side, None);
                }
            }
        }

        pair.enabled = pair.enabled && pair.has_image();
        pair
    }

    async fn persist(&self, settings: &WriterBackground) -> Result<(), AppError> {
        let value = serde_json::to_string(settings).map_err(|_| invalid("背景设置序列化失败"))?;

        AppSettingsRepository::new(self.pool)
            .set(
                WRITER_BACKGROUND_SETTINGS_KEY,
                &value,
                &Utc::now().to_rfc3339(),
            )
            .await
    }

    async fn remove_file(&self, relative: &str) {
        if let Ok(path) = self.layout.resolve_in_library(relative) {
            let storage = FileStorageService::new(self.layout.clone());
            let _ = storage
                .remove_or_queue(self.pool, &path, "writer_background_replaced")
                .await;
        }
    }
}

fn normalize(mut settings: WriterBackground) -> WriterBackground {
    for side in [WriterBackgroundSide::Light, WriterBackgroundSide::Dark] {
        let slot: &mut WriterBackgroundSlot = match side {
            WriterBackgroundSide::Light => &mut settings.light,
            WriterBackgroundSide::Dark => &mut settings.dark,
        };

        slot.opacity = if slot.opacity.is_finite() {
            slot.opacity.clamp(MIN_OPACITY, 1.0)
        } else {
            WriterBackgroundSlot::default().opacity
        };

        slot.blur = if slot.blur.is_finite() {
            slot.blur.clamp(0.0, MAX_BLUR)
        } else {
            WriterBackgroundSlot::default().blur
        };

        let fill = slot.fill.trim().to_lowercase();
        slot.fill = if WRITER_BACKGROUND_FILLS.contains(&fill.as_str()) {
            fill
        } else {
            WriterBackgroundSlot::default().fill
        };
    }

    settings.enabled = settings.enabled && settings.has_image();
    settings
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_BACKGROUND_INVALID", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;
    use std::path::Path;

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
        let root = std::env::temp_dir().join(format!("ripple-writer-bg-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    fn write_png(path: &Path) {
        let mut bytes = vec![0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a];
        bytes.extend_from_slice(&[0u8; 32]);
        std::fs::write(path, bytes).expect("png");
    }

    #[tokio::test]
    async fn saves_and_normalizes_settings() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = WriterBackgroundService::new(&pool, &layout);

        let defaults = service.get().await.expect("defaults");
        assert!(!defaults.enabled);
        assert_eq!(defaults.light.fill, "cover");
        assert_eq!(defaults.dark.opacity, 0.25);

        let saved = service
            .save(WriterBackground {
                enabled: true,
                light: WriterBackgroundSlot {
                    opacity: 0.8,
                    fill: "tile".to_string(),
                    blur: 99.0,
                    ..WriterBackgroundSlot::default()
                },
                dark: WriterBackgroundSlot {
                    opacity: 99.0,
                    fill: "stretch".to_string(),
                    blur: -3.0,
                    ..WriterBackgroundSlot::default()
                },
            })
            .await
            .expect("save");

        assert_eq!(saved.light.opacity, 0.8);
        assert_eq!(saved.light.fill, "tile");
        assert_eq!(saved.light.blur, MAX_BLUR);
        assert_eq!(saved.dark.opacity, 1.0);
        assert_eq!(saved.dark.fill, "cover");
        assert_eq!(saved.dark.blur, 0.0);
        // 没有图片时 enabled 自动收敛为 false。
        assert!(!saved.enabled);

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn imports_replaces_and_clears_image_sides() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = WriterBackgroundService::new(&pool, &layout);
        let source = layout.root.join("wallpaper.png");
        write_png(&source);
        let path = source.to_string_lossy().to_string();

        let saved = service
            .set_image(WriterBackgroundSide::Light, &path)
            .await
            .expect("set image");
        let first = saved.light.relative_path.clone().expect("relative path");
        assert!(first.starts_with("backgrounds/writer-"));
        assert!(layout
            .resolve_in_library(&first)
            .expect("resolve")
            .is_file());
        assert!(saved.enabled);

        let replaced = service
            .set_image(WriterBackgroundSide::Light, &path)
            .await
            .expect("replace image");
        let second = replaced.light.relative_path.clone().expect("relative path");
        assert_ne!(first, second);
        assert!(!layout.resolve_in_library(&first).expect("resolve").exists());

        let dark = service
            .set_image(WriterBackgroundSide::Dark, &path)
            .await
            .expect("set dark image");
        assert!(dark.dark.relative_path.is_some());

        let cleared = service
            .clear_image(WriterBackgroundSide::Light)
            .await
            .expect("clear light");
        assert!(cleared.light.relative_path.is_none());
        assert!(cleared.dark.relative_path.is_some());
        assert!(cleared.enabled);

        let reset = service.reset().await.expect("reset");
        assert!(!reset.enabled);
        assert!(reset.light.relative_path.is_none());
        assert!(reset.dark.relative_path.is_none());
        assert!(!layout
            .resolve_in_library(&second)
            .expect("resolve")
            .exists());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn rejects_invalid_image_and_missing_path() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = WriterBackgroundService::new(&pool, &layout);

        let text = layout.root.join("not-image.png");
        std::fs::write(&text, b"hello").expect("write");
        let error = service
            .set_image(WriterBackgroundSide::Light, &text.to_string_lossy())
            .await
            .expect_err("invalid image");
        assert_eq!(error.code(), "WRITER_BACKGROUND_INVALID");

        let error = service
            .set_image(WriterBackgroundSide::Light, "missing.png")
            .await
            .expect_err("missing file");
        assert_eq!(error.code(), "WRITER_BACKGROUND_INVALID");

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn prunes_missing_image_path_on_load() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = WriterBackgroundService::new(&pool, &layout);

        service
            .persist(&WriterBackground {
                enabled: true,
                light: WriterBackgroundSlot {
                    relative_path: Some("backgrounds/missing.png".to_string()),
                    ..WriterBackgroundSlot::default()
                },
                ..WriterBackground::default()
            })
            .await
            .expect("persist");

        let loaded = service.get().await.expect("load");
        assert!(loaded.light.relative_path.is_none());
        assert!(!loaded.enabled);

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
