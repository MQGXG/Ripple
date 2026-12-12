use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::writer_sound::WriterSound;
use crate::error::AppError;
use crate::infrastructure::database::repositories::writer_sound_repository::WriterSoundRepository;
use crate::infrastructure::filesystem::disk;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

const MAX_NAME_CHARS: usize = 40;
const MAX_SOUND_BYTES: u64 = 20 * 1024 * 1024;
const DISK_SPACE_MARGIN_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug)]
pub struct ValidatedSound {
    pub path: PathBuf,
    pub extension: &'static str,
    pub default_name: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SoundSourceError {
    InvalidPath,
    Missing,
    Unreadable,
    Empty,
    TooLarge,
    Unsupported,
}

impl SoundSourceError {
    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidPath => "音效路径为空或过长",
            Self::Missing => "音效文件不存在",
            Self::Unreadable => "无法读取音效文件",
            Self::Empty => "音效文件为空",
            Self::TooLarge => "音效文件不能超过 20 MB",
            Self::Unsupported => "只支持 WAV、OGG、MP3 音效",
        }
    }
}

/// 校验用户选择的本地音频，按文件头判断真实格式，不只信任扩展名。
pub fn validate_sound_source(path: &str) -> Result<ValidatedSound, SoundSourceError> {
    let trimmed = path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > 4_096 {
        return Err(SoundSourceError::InvalidPath);
    }

    let target = Path::new(trimmed);

    if !target.is_file() {
        return Err(SoundSourceError::Missing);
    }

    let metadata = std::fs::metadata(target).map_err(|_| SoundSourceError::Unreadable)?;

    if metadata.len() == 0 {
        return Err(SoundSourceError::Empty);
    }

    if metadata.len() > MAX_SOUND_BYTES {
        return Err(SoundSourceError::TooLarge);
    }

    let mut header = [0u8; 12];
    let mut file = File::open(target).map_err(|_| SoundSourceError::Unreadable)?;
    let read = file
        .read(&mut header)
        .map_err(|_| SoundSourceError::Unreadable)?;

    let extension = detect_sound_format(&header[..read]).ok_or(SoundSourceError::Unsupported)?;
    let default_name = target
        .file_stem()
        .map(|stem| {
            stem.to_string_lossy()
                .trim()
                .chars()
                .take(MAX_NAME_CHARS)
                .collect()
        })
        .filter(|name: &String| !name.is_empty())
        .unwrap_or_else(|| "导入音效".to_string());

    Ok(ValidatedSound {
        path: target.to_path_buf(),
        extension,
        default_name,
        size_bytes: metadata.len(),
    })
}

fn detect_sound_format(header: &[u8]) -> Option<&'static str> {
    if header.starts_with(b"RIFF") && header.get(8..12) == Some(b"WAVE") {
        return Some("wav");
    }

    if header.starts_with(b"OggS") {
        return Some("ogg");
    }

    if header.starts_with(b"ID3") {
        return Some("mp3");
    }

    if header.len() >= 2 && header[0] == 0xFF && (header[1] & 0xE0) == 0xE0 {
        return Some("mp3");
    }

    None
}

pub struct WriterSoundService<'a> {
    pool: &'a SqlitePool,
    layout: &'a StorageLayout,
}

impl<'a> WriterSoundService<'a> {
    pub fn new(pool: &'a SqlitePool, layout: &'a StorageLayout) -> Self {
        Self { pool, layout }
    }

    pub async fn list(&self) -> Result<Vec<WriterSound>, AppError> {
        WriterSoundRepository::new(self.pool).list().await
    }

    pub async fn import(
        &self,
        source_path: &str,
        name: Option<&str>,
    ) -> Result<WriterSound, AppError> {
        let validated =
            validate_sound_source(source_path).map_err(|error| invalid(error.message()))?;
        let name = normalize_name(name.unwrap_or(&validated.default_name))?;
        let repository = WriterSoundRepository::new(self.pool);
        let hash = FileStorageService::hash_file(&validated.path)
            .map_err(|_| invalid("读取音效文件失败"))?;

        if let Some(existing) = repository.get_by_hash(&hash).await? {
            if existing.name == name {
                return Ok(existing);
            }

            let mut tx = self.pool.begin().await?;
            WriterSoundRepository::rename_in(&mut tx, &existing.id, &name).await?;
            tx.commit().await?;

            return ok_or_not_found(repository.get(&existing.id).await?);
        }

        ensure_disk_space(self.layout, validated.size_bytes)?;

        let relative = format!("sounds/{}.{}", hash, validated.extension);
        let storage = FileStorageService::new(self.layout.clone());
        let outcome = storage
            .import_into_library(&validated.path, &relative)
            .map_err(|error| match &error {
                AppError::Io(io) if disk::is_disk_full(io) => invalid("磁盘空间不足，无法导入音效"),
                _ => invalid("复制音效文件失败"),
            })?;

        let sound = WriterSound {
            id: Uuid::new_v4().to_string(),
            name,
            relative_path: outcome.relative_path.clone(),
            hash,
            format: validated.extension.to_string(),
            size_bytes: outcome.size_bytes as i64,
            created_at: Utc::now().to_rfc3339(),
        };

        let mut tx = self.pool.begin().await?;

        if let Err(error) = WriterSoundRepository::create_in(&mut tx, &sound).await {
            tx.rollback().await?;
            remove_in_library(self.layout, &outcome.relative_path);
            return Err(error);
        }

        tx.commit().await?;
        Ok(sound)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = id.trim();

        if id.is_empty() || id.chars().count() > 64 {
            return Err(sound_not_found());
        }

        let repository = WriterSoundRepository::new(self.pool);
        let sound = repository.get(id).await?.ok_or_else(sound_not_found)?;
        let mut tx = self.pool.begin().await?;

        if !WriterSoundRepository::delete_in(&mut tx, id).await? {
            tx.rollback().await?;
            return Err(sound_not_found());
        }

        tx.commit().await?;

        if let Ok(path) = self.layout.resolve_in_library(&sound.relative_path) {
            FileStorageService::new(self.layout.clone())
                .remove_or_queue(self.pool, &path, "writer_sound_deleted")
                .await?;
        }

        Ok(())
    }
}

fn ensure_disk_space(layout: &StorageLayout, size: u64) -> Result<(), AppError> {
    if let Some(available) = disk::available_bytes(&layout.library_dir) {
        if size.saturating_add(DISK_SPACE_MARGIN_BYTES) > available {
            return Err(AppError::business(
                "WRITER_SOUND_INVALID",
                "磁盘空间不足，无法导入音效",
            ));
        }
    }

    Ok(())
}

fn normalize_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim();

    if name.is_empty() {
        return Err(invalid("音效名称不能为空"));
    }

    if name.chars().count() > MAX_NAME_CHARS {
        return Err(invalid("音效名称不能超过 40 个字符"));
    }

    Ok(name.to_string())
}

fn remove_in_library(layout: &StorageLayout, relative: &str) {
    if let Ok(path) = layout.resolve_in_library(relative) {
        let _ = std::fs::remove_file(path);
    }
}

fn ok_or_not_found(sound: Option<WriterSound>) -> Result<WriterSound, AppError> {
    sound.ok_or_else(sound_not_found)
}

fn sound_not_found() -> AppError {
    AppError::business("WRITER_SOUND_NOT_FOUND", "音效不存在或已删除")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_SOUND_INVALID", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_context() -> (SqlitePool, StorageLayout) {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memory database");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations");

        let root = std::env::temp_dir().join(format!("ripple-sounds-{}", Uuid::new_v4()));
        let layout = StorageLayout::create(&root).expect("layout");
        (pool, layout)
    }

    fn write_sound(dir: &Path, name: &str, header: &[u8]) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, header).expect("write sound");
        path
    }

    #[test]
    fn detects_real_audio_headers() {
        let dir = std::env::temp_dir().join(format!("ripple-sound-detect-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("dir");

        let wav = write_sound(&dir, "sample.wav", b"RIFF\0\0\0\0WAVEfmt ");
        let ogg = write_sound(&dir, "sample.ogg", b"OggS\0\0\0\0\0\0\0\0");
        let mp3 = write_sound(&dir, "sample.mp3", b"ID3\0\0\0\0\0\0\0\0\0");
        let fake = write_sound(&dir, "fake.wav", b"hello-world!");

        assert_eq!(
            validate_sound_source(&wav.to_string_lossy())
                .expect("wav")
                .extension,
            "wav"
        );
        assert_eq!(
            validate_sound_source(&ogg.to_string_lossy())
                .expect("ogg")
                .extension,
            "ogg"
        );
        assert_eq!(
            validate_sound_source(&mp3.to_string_lossy())
                .expect("mp3")
                .extension,
            "mp3"
        );
        assert_eq!(
            validate_sound_source(&fake.to_string_lossy()).unwrap_err(),
            SoundSourceError::Unsupported
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn imports_deduplicates_and_deletes_sounds() {
        let (pool, layout) = test_context().await;
        let source = write_sound(&layout.root, "click.wav", b"RIFF\0\0\0\0WAVEfmt ");
        let source_text = source.to_string_lossy().to_string();
        let service = WriterSoundService::new(&pool, &layout);

        let first = service
            .import(&source_text, None)
            .await
            .expect("first import");
        assert_eq!(first.name, "click");
        assert!(layout
            .resolve_in_library(&first.relative_path)
            .expect("path")
            .exists());

        let duplicate = service
            .import(&source_text, Some("重命名音效"))
            .await
            .expect("duplicate import");
        assert_eq!(duplicate.id, first.id);
        assert_eq!(duplicate.name, "重命名音效");
        assert_eq!(service.list().await.expect("list").len(), 1);

        service.delete(&first.id).await.expect("delete");
        assert!(service.list().await.expect("list").is_empty());
        assert!(!layout
            .resolve_in_library(&first.relative_path)
            .expect("path")
            .exists());
    }
}
