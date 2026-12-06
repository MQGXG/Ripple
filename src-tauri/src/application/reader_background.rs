use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::reader_background::{
    ReaderBackground, ReaderBackgroundSlot, READER_BACKGROUND_FILLS,
};
use crate::error::AppError;
use crate::infrastructure::database::repositories::app_settings_repository::AppSettingsRepository;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

pub const READER_BACKGROUND_SETTINGS_KEY: &str = "reader.background";

pub const READER_BACKGROUND_BOOK_PREFIX: &str = "reader.background.book.";
const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
const MAX_BOOK_ID_CHARS: usize = 64;
const MIN_OPACITY: f64 = 0.05;
const MAX_BLUR: f64 = 24.0;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BackgroundSide {
    Light,
    Dark,
}

impl BackgroundSide {
    fn parse(value: &str) -> Result<Self, AppError> {
        match value.trim().to_lowercase().as_str() {
            "light" => Ok(Self::Light),
            "dark" => Ok(Self::Dark),
            _ => Err(invalid("背景图侧别无效")),
        }
    }
}

fn side_slot_mut(pair: &mut ReaderBackground, side: BackgroundSide) -> &mut ReaderBackgroundSlot {
    match side {
        BackgroundSide::Light => &mut pair.light,
        BackgroundSide::Dark => &mut pair.dark,
    }
}

#[derive(Debug)]
pub struct ReaderBackgroundState {
    pub global: ReaderBackground,
    pub book: Option<ReaderBackground>,
}

pub struct ReaderBackgroundService<'a> {
    pool: &'a SqlitePool,
    layout: &'a StorageLayout,
}

impl<'a> ReaderBackgroundService<'a> {
    pub fn new(pool: &'a SqlitePool, layout: &'a StorageLayout) -> Self {
        Self { pool, layout }
    }

    pub async fn state(&self, book_id: Option<&str>) -> Result<ReaderBackgroundState, AppError> {
        let book_key = self.book_key(book_id).await?;
        let global = self.prune(
            self.read_pair(READER_BACKGROUND_SETTINGS_KEY)
                .await?
                .unwrap_or_default(),
        );
        let book = match book_key.as_deref() {
            Some(key) => self.read_pair(key).await?.map(|pair| self.prune(pair)),
            None => None,
        };

        Ok(ReaderBackgroundState { global, book })
    }

    pub async fn save(
        &self,
        book_id: Option<&str>,
        settings: ReaderBackground,
    ) -> Result<ReaderBackgroundState, AppError> {
        let key = self.scope_key(book_id).await?;
        self.persist(&key, &normalize(settings)).await?;
        self.state(book_id).await
    }

    pub async fn set_image(
        &self,
        book_id: Option<&str>,
        side: &str,
        source_path: &str,
    ) -> Result<ReaderBackgroundState, AppError> {
        let side = BackgroundSide::parse(side)?;
        let (source, extension) = validate_image_path(source_path)?;
        let key = self.scope_key(book_id).await?;
        let mut pair = self.read_pair(&key).await?.unwrap_or_default();

        let relative = format!("backgrounds/{}.{}", Uuid::new_v4(), extension);
        let storage = FileStorageService::new(self.layout.clone());
        storage
            .import_into_library(&source, &relative)
            .map_err(|_| invalid("复制背景图失败"))?;

        let old = side_slot_mut(&mut pair, side)
            .relative_path
            .replace(relative.clone());
        pair.enabled = true;
        let pair = normalize(pair);

        if let Err(error) = self.persist(&key, &pair).await {
            if let Ok(path) = self.layout.resolve_in_library(&relative) {
                let _ = std::fs::remove_file(path);
            }

            return Err(error);
        }

        if let Some(old) = old {
            self.remove_file(&old).await;
        }

        self.state(book_id).await
    }

    pub async fn clear_image(
        &self,
        book_id: Option<&str>,
        side: &str,
    ) -> Result<ReaderBackgroundState, AppError> {
        let side = BackgroundSide::parse(side)?;
        let key = self.scope_key(book_id).await?;
        let Some(mut pair) = self.read_pair(&key).await? else {
            return self.state(book_id).await;
        };

        let old = side_slot_mut(&mut pair, side).relative_path.take();
        pair.enabled = pair.enabled && pair.has_image();
        let pair = normalize(pair);
        self.persist(&key, &pair).await?;

        if let Some(old) = old {
            self.remove_file(&old).await;
        }

        self.state(book_id).await
    }

    pub async fn reset(&self, book_id: Option<&str>) -> Result<ReaderBackgroundState, AppError> {
        let key = self.scope_key(book_id).await?;
        let pair = self.read_pair(&key).await?.unwrap_or_default();

        for slot in pair.slots() {
            if let Some(relative) = slot.relative_path.as_deref() {
                self.remove_file(relative).await;
            }
        }

        AppSettingsRepository::new(self.pool).delete(&key).await?;
        self.state(book_id).await
    }

    async fn scope_key(&self, book_id: Option<&str>) -> Result<String, AppError> {
        match self.book_key(book_id).await? {
            Some(key) => Ok(key),
            None => Ok(READER_BACKGROUND_SETTINGS_KEY.to_string()),
        }
    }

    async fn book_key(&self, book_id: Option<&str>) -> Result<Option<String>, AppError> {
        let Some(book_id) = book_id else {
            return Ok(None);
        };

        let book_id = book_id.trim();

        if book_id.is_empty() || book_id.chars().count() > MAX_BOOK_ID_CHARS {
            return Err(invalid("书籍 ID 无效"));
        }

        if BookRepository::new(self.pool).get(book_id).await?.is_none() {
            return Err(AppError::business(
                "READER_BACKGROUND_BOOK_NOT_FOUND",
                "书籍不存在或已删除",
            ));
        }

        Ok(Some(format!("{READER_BACKGROUND_BOOK_PREFIX}{book_id}")))
    }

    async fn read_pair(&self, key: &str) -> Result<Option<ReaderBackground>, AppError> {
        let raw = AppSettingsRepository::new(self.pool).get(key).await?;

        Ok(raw.and_then(|value| serde_json::from_str::<ReaderBackground>(&value).ok()))
    }

    fn prune(&self, pair: ReaderBackground) -> ReaderBackground {
        let mut pair = normalize(pair);

        for slot in [&mut pair.light, &mut pair.dark] {
            if let Some(relative) = slot.relative_path.as_deref() {
                let exists = self
                    .layout
                    .resolve_in_library(relative)
                    .map(|path| path.is_file())
                    .unwrap_or(false);

                if !exists {
                    slot.relative_path = None;
                }
            }
        }

        pair.enabled = pair.enabled && pair.has_image();
        pair
    }

    async fn persist(&self, key: &str, settings: &ReaderBackground) -> Result<(), AppError> {
        let value = serde_json::to_string(settings).map_err(|_| invalid("背景设置序列化失败"))?;

        AppSettingsRepository::new(self.pool)
            .set(key, &value, &Utc::now().to_rfc3339())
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

fn normalize(mut settings: ReaderBackground) -> ReaderBackground {
    for slot in [&mut settings.light, &mut settings.dark] {
        slot.opacity = if slot.opacity.is_finite() {
            slot.opacity.clamp(MIN_OPACITY, 1.0)
        } else {
            ReaderBackgroundSlot::default().opacity
        };

        slot.blur = if slot.blur.is_finite() {
            slot.blur.clamp(0.0, MAX_BLUR)
        } else {
            ReaderBackgroundSlot::default().blur
        };

        let fill = slot.fill.trim().to_lowercase();
        slot.fill = if READER_BACKGROUND_FILLS.contains(&fill.as_str()) {
            fill
        } else {
            ReaderBackgroundSlot::default().fill
        };
    }

    settings.enabled = settings.enabled && settings.has_image();
    settings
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

        sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES ('book-1', '观澜', '[]', 'txt', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");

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

    fn slot(path: Option<&str>) -> ReaderBackgroundSlot {
        ReaderBackgroundSlot {
            relative_path: path.map(str::to_string),
            ..ReaderBackgroundSlot::default()
        }
    }

    #[tokio::test]
    async fn saves_and_normalizes_settings() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = ReaderBackgroundService::new(&pool, &layout);

        let defaults = service.state(None).await.expect("defaults");
        assert!(!defaults.global.enabled);
        assert_eq!(defaults.global.light.fill, "cover");
        assert_eq!(defaults.global.dark.opacity, 0.25);
        assert!(defaults.book.is_none());

        let saved = service
            .save(
                None,
                ReaderBackground {
                    enabled: true,
                    light: ReaderBackgroundSlot {
                        opacity: 0.8,
                        fill: "tile".to_string(),
                        blur: 99.0,
                        ..ReaderBackgroundSlot::default()
                    },
                    dark: ReaderBackgroundSlot {
                        opacity: 99.0,
                        fill: "stretch".to_string(),
                        blur: -3.0,
                        ..ReaderBackgroundSlot::default()
                    },
                },
            )
            .await
            .expect("save");
        assert_eq!(saved.global.light.opacity, 0.8);
        assert_eq!(saved.global.light.fill, "tile");
        assert_eq!(saved.global.light.blur, MAX_BLUR);
        assert_eq!(saved.global.dark.opacity, 1.0);
        assert_eq!(saved.global.dark.fill, "cover");
        assert_eq!(saved.global.dark.blur, 0.0);
        // 没有图片时 enabled 自动收敛为 false。
        assert!(!saved.global.enabled);

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn imports_replaces_and_clears_image_sides() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = ReaderBackgroundService::new(&pool, &layout);
        let source = layout.root.join("wallpaper.png");
        write_png(&source);
        let path = source.to_string_lossy().to_string();

        let saved = service
            .set_image(None, "light", &path)
            .await
            .expect("light image");
        let light_path = saved.global.light.relative_path.clone().expect("light");
        assert!(saved.global.enabled);
        assert!(saved.global.dark.relative_path.is_none());
        let first = layout.resolve_in_library(&light_path).expect("resolve");
        assert!(first.is_file());

        let replaced = service
            .set_image(None, "light", &path)
            .await
            .expect("replace light");
        assert_ne!(
            replaced.global.light.relative_path.as_deref(),
            Some(light_path.as_str())
        );
        assert!(!first.exists());

        let with_dark = service
            .set_image(None, "dark", &path)
            .await
            .expect("dark image");
        assert!(with_dark.global.dark.relative_path.is_some());

        let cleared = service
            .clear_image(None, "light")
            .await
            .expect("clear light");
        assert!(cleared.global.light.relative_path.is_none());
        assert!(cleared.global.dark.relative_path.is_some());
        assert!(cleared.global.enabled);

        let reset = service.reset(None).await.expect("reset");
        assert!(!reset.global.enabled);
        assert!(reset.global.light.relative_path.is_none());
        assert!(reset.global.dark.relative_path.is_none());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn keeps_book_override_separate_from_global() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = ReaderBackgroundService::new(&pool, &layout);
        let source = layout.root.join("wallpaper.png");
        write_png(&source);
        let path = source.to_string_lossy().to_string();

        service
            .set_image(None, "light", &path)
            .await
            .expect("global image");

        let book = service
            .save(
                Some("book-1"),
                ReaderBackground {
                    enabled: false,
                    light: slot(None),
                    dark: slot(None),
                },
            )
            .await
            .expect("book override");
        assert!(book.book.is_some());
        assert!(book.global.light.relative_path.is_some());

        let book_image = service
            .set_image(Some("book-1"), "dark", &path)
            .await
            .expect("book image");
        assert!(book_image
            .book
            .as_ref()
            .unwrap()
            .dark
            .relative_path
            .is_some());
        assert!(book_image.global.dark.relative_path.is_none());

        let reset = service.reset(Some("book-1")).await.expect("reset book");
        assert!(reset.book.is_none());
        assert!(reset.global.light.relative_path.is_some());

        let error = service
            .state(Some("missing"))
            .await
            .expect_err("missing book");
        assert_eq!(error.code(), "READER_BACKGROUND_BOOK_NOT_FOUND");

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
            .set_image(None, "light", &text.to_string_lossy())
            .await
            .expect_err("invalid magic");
        assert_eq!(error.code(), "READER_BACKGROUND_INVALID");

        let error = service
            .set_image(None, "light", "missing.png")
            .await
            .expect_err("missing");
        assert_eq!(error.code(), "READER_BACKGROUND_INVALID");

        let error = service
            .set_image(None, "side", "missing.png")
            .await
            .expect_err("invalid side");
        assert_eq!(error.code(), "READER_BACKGROUND_INVALID");

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn prunes_missing_image_paths_on_load() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = ReaderBackgroundService::new(&pool, &layout);

        let settings = ReaderBackground {
            enabled: true,
            light: slot(Some("backgrounds/missing.png")),
            dark: slot(None),
        };
        service
            .persist(READER_BACKGROUND_SETTINGS_KEY, &settings)
            .await
            .expect("persist");

        let loaded = service.state(None).await.expect("load");
        assert!(!loaded.global.enabled);
        assert!(loaded.global.light.relative_path.is_none());

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
