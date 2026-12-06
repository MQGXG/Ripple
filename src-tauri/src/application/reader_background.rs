use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::reader_background::{ReaderBackground, READER_BACKGROUND_FILLS};
use crate::error::AppError;
use crate::infrastructure::database::repositories::app_settings_repository::AppSettingsRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

pub const READER_BACKGROUND_SETTINGS_KEY: &str = "reader.background";

const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
const MIN_OPACITY: f64 = 0.05;
const MAX_BLUR: f64 = 24.0;

pub struct ReaderBackgroundUpdate {
    pub enabled: bool,
    pub opacity: f64,
    pub fill: String,
    pub blur: f64,
}

pub struct ReaderBackgroundService<'a> {
    pool: &'a SqlitePool,
    layout: &'a StorageLayout,
}

impl<'a> ReaderBackgroundService<'a> {
    pub fn new(pool: &'a SqlitePool, layout: &'a StorageLayout) -> Self {
        Self { pool, layout }
    }

    pub async fn load(&self) -> Result<ReaderBackground, AppError> {
        let mut settings = self.read_settings().await?;

        if let Some(relative) = settings.relative_path.as_deref() {
            let exists = self
                .layout
                .resolve_in_library(relative)
                .map(|path| path.is_file())
                .unwrap_or(false);

            if !exists {
                settings.relative_path = None;
                settings.enabled = false;
            }
        }

        Ok(settings)
    }

    pub async fn save(&self, update: ReaderBackgroundUpdate) -> Result<ReaderBackground, AppError> {
        let current = self.read_settings().await?;

        if update.enabled && current.relative_path.is_none() {
            return Err(invalid("请先选择背景图"));
        }

        let settings = normalize(ReaderBackground {
            enabled: update.enabled,
            relative_path: current.relative_path,
            opacity: update.opacity,
            fill: update.fill,
            blur: update.blur,
        });

        self.persist(&settings).await?;

        Ok(settings)
    }

    pub async fn set_image(&self, source_path: &str) -> Result<ReaderBackground, AppError> {
        let (source, extension) = validate_image_path(source_path)?;
        let current = self.read_settings().await?;

        let relative = format!("backgrounds/{}.{}", Uuid::new_v4(), extension);
        let storage = FileStorageService::new(self.layout.clone());
        storage
            .import_into_library(&source, &relative)
            .map_err(|_| invalid("复制背景图失败"))?;

        let settings = normalize(ReaderBackground {
            enabled: true,
            relative_path: Some(relative.clone()),
            opacity: current.opacity,
            fill: current.fill,
            blur: current.blur,
        });

        if let Err(error) = self.persist(&settings).await {
            if let Ok(path) = self.layout.resolve_in_library(&relative) {
                let _ = std::fs::remove_file(path);
            }

            return Err(error);
        }

        if let Some(old) = current.relative_path.as_deref() {
            self.remove_file(old).await;
        }

        Ok(settings)
    }

    pub async fn clear(&self) -> Result<ReaderBackground, AppError> {
        let current = self.read_settings().await?;

        if let Some(old) = current.relative_path.as_deref() {
            self.remove_file(old).await;
        }

        let settings = ReaderBackground {
            enabled: false,
            relative_path: None,
            ..current
        };

        self.persist(&settings).await?;

        Ok(settings)
    }

    async fn read_settings(&self) -> Result<ReaderBackground, AppError> {
        let raw = AppSettingsRepository::new(self.pool)
            .get(READER_BACKGROUND_SETTINGS_KEY)
            .await?;

        let settings = raw
            .and_then(|value| serde_json::from_str::<ReaderBackground>(&value).ok())
            .unwrap_or_default();

        Ok(normalize(settings))
    }

    async fn persist(&self, settings: &ReaderBackground) -> Result<(), AppError> {
        let value = serde_json::to_string(settings)
            .map_err(|_| AppError::business("READER_BACKGROUND_INVALID", "背景设置序列化失败"))?;

        AppSettingsRepository::new(self.pool)
            .set(
                READER_BACKGROUND_SETTINGS_KEY,
                &value,
                &Utc::now().to_rfc3339(),
            )
            .await
    }

    async fn remove_file(&self, relative: &str) {
        if let Ok(path) = self.layout.resolve_in_library(relative) {
            let storage = FileStorageService::new(self.layout.clone());
            let _ = storage
                .remove_or_queue(self.pool, &path, "reader_background_replaced")
                .await;
        }
    }
}

fn normalize(settings: ReaderBackground) -> ReaderBackground {
    let opacity = if settings.opacity.is_finite() {
        settings.opacity.clamp(MIN_OPACITY, 1.0)
    } else {
        ReaderBackground::default().opacity
    };

    let blur = if settings.blur.is_finite() {
        settings.blur.clamp(0.0, MAX_BLUR)
    } else {
        ReaderBackground::default().blur
    };

    let fill = settings.fill.trim().to_lowercase();
    let fill = if READER_BACKGROUND_FILLS.contains(&fill.as_str()) {
        fill
    } else {
        ReaderBackground::default().fill
    };

    ReaderBackground {
        enabled: settings.enabled && settings.relative_path.is_some(),
        relative_path: settings.relative_path,
        opacity,
        fill,
        blur,
    }
}

fn validate_image_path(path: &str) -> Result<(PathBuf, &'static str), AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > 4_096 {
        return Err(invalid("图片路径为空或过长"));
    }

    let target = Path::new(trimmed);

    if !target.is_file() {
        return Err(invalid("图片文件不存在"));
    }

    let metadata = std::fs::metadata(target).map_err(|_| invalid("无法读取图片"))?;

    if metadata.len() == 0 {
        return Err(invalid("图片文件为空"));
    }

    if metadata.len() > MAX_IMAGE_BYTES {
        return Err(invalid("图片不能超过 10 MB"));
    }

    let mut header = [0u8; 12];
    let mut file = File::open(target).map_err(|_| invalid("无法读取图片"))?;
    let read = file
        .read(&mut header)
        .map_err(|_| invalid("无法读取图片"))?;

    let extension = detect_image_format(&header[..read])
        .ok_or_else(|| invalid("只支持 PNG、JPG、WebP 图片"))?;

    Ok((target.to_path_buf(), extension))
}

fn detect_image_format(header: &[u8]) -> Option<&'static str> {
    if header.starts_with(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Some("png");
    }

    if header.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("jpg");
    }

    if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
        return Some("webp");
    }

    None
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("READER_BACKGROUND_INVALID", message)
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
        let root = std::env::temp_dir().join(format!("ripple-bg-{}", Uuid::new_v4()));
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
        let service = ReaderBackgroundService::new(&pool, &layout);

        let defaults = service.load().await.expect("defaults");
        assert!(!defaults.enabled);
        assert_eq!(defaults.fill, "cover");
        assert_eq!(defaults.opacity, 0.25);

        let saved = service
            .save(ReaderBackgroundUpdate {
                enabled: false,
                opacity: 0.8,
                fill: "tile".to_string(),
                blur: 99.0,
            })
            .await
            .expect("save");
        assert_eq!(saved.opacity, 0.8);
        assert_eq!(saved.fill, "tile");
        assert_eq!(saved.blur, MAX_BLUR);

        let invalid_fill = service
            .save(ReaderBackgroundUpdate {
                enabled: false,
                opacity: 99.0,
                fill: "stretch".to_string(),
                blur: -3.0,
            })
            .await
            .expect("save");
        assert_eq!(invalid_fill.opacity, 1.0);
        assert_eq!(invalid_fill.fill, "cover");
        assert_eq!(invalid_fill.blur, 0.0);

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn imports_and_clears_background_image() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = ReaderBackgroundService::new(&pool, &layout);
        let source = layout.root.join("wallpaper.png");
        write_png(&source);

        let saved = service
            .set_image(&source.to_string_lossy())
            .await
            .expect("set image");
        let relative = saved.relative_path.clone().expect("path");
        assert!(saved.enabled);
        assert!(layout
            .resolve_in_library(&relative)
            .expect("resolve")
            .is_file());

        let first = layout.resolve_in_library(&relative).expect("resolve first");

        let replaced = service
            .set_image(&source.to_string_lossy())
            .await
            .expect("replace");
        assert_ne!(replaced.relative_path.as_deref(), Some(relative.as_str()));
        assert!(!first.exists());

        let cleared = service.clear().await.expect("clear");
        assert!(!cleared.enabled);
        assert!(cleared.relative_path.is_none());
        assert!(!layout
            .resolve_in_library(replaced.relative_path.as_deref().expect("path"))
            .expect("resolve")
            .exists());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn rejects_invalid_images() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = ReaderBackgroundService::new(&pool, &layout);

        let text = layout.root.join("not-image.png");
        std::fs::write(&text, b"hello").expect("write");
        let error = service
            .set_image(&text.to_string_lossy())
            .await
            .expect_err("invalid magic");
        assert_eq!(error.code(), "READER_BACKGROUND_INVALID");

        let error = service.set_image("missing.png").await.expect_err("missing");
        assert_eq!(error.code(), "READER_BACKGROUND_INVALID");

        let error = service
            .save(ReaderBackgroundUpdate {
                enabled: true,
                opacity: 0.5,
                fill: "cover".to_string(),
                blur: 0.0,
            })
            .await
            .expect_err("enabled without image");
        assert_eq!(error.code(), "READER_BACKGROUND_INVALID");

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn clears_missing_image_path_on_load() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = ReaderBackgroundService::new(&pool, &layout);

        let settings = ReaderBackground {
            enabled: true,
            relative_path: Some("backgrounds/missing.png".to_string()),
            opacity: 0.5,
            fill: "cover".to_string(),
            blur: 0.0,
        };
        service.persist(&settings).await.expect("persist");

        let loaded = service.load().await.expect("load");
        assert!(!loaded.enabled);
        assert!(loaded.relative_path.is_none());

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
