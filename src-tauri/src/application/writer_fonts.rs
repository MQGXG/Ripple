use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::writer_font::WriterFont;
use crate::error::AppError;
use crate::infrastructure::database::repositories::writer_font_repository::WriterFontRepository;
use crate::infrastructure::filesystem::disk;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

const MAX_NAME_CHARS: usize = 40;
const DISK_SPACE_MARGIN_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug)]
pub struct ValidatedFont {
    pub path: PathBuf,
    pub extension: &'static str,
    pub default_name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontSourceError {
    InvalidPath,
    Missing,
    Unreadable,
    Empty,
    Unsupported,
}

impl FontSourceError {
    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidPath => "字体路径为空或过长",
            Self::Missing => "字体文件不存在",
            Self::Unreadable => "无法读取字体文件",
            Self::Empty => "字体文件为空",
            Self::Unsupported => "只支持 TTF、OTF 字体",
        }
    }
}

/// 校验用户选择的本地字体，按文件头判断真实格式，不只信任扩展名。
pub fn validate_font_source(path: &str) -> Result<ValidatedFont, FontSourceError> {
    let trimmed = path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > 4_096 {
        return Err(FontSourceError::InvalidPath);
    }

    let target = Path::new(trimmed);

    if !target.is_file() {
        return Err(FontSourceError::Missing);
    }

    let metadata = std::fs::metadata(target).map_err(|_| FontSourceError::Unreadable)?;

    if metadata.len() == 0 {
        return Err(FontSourceError::Empty);
    }

    let mut header = [0u8; 4];
    let mut file = File::open(target).map_err(|_| FontSourceError::Unreadable)?;
    let read = file
        .read(&mut header)
        .map_err(|_| FontSourceError::Unreadable)?;

    let extension = detect_font_format(&header[..read]).ok_or(FontSourceError::Unsupported)?;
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
        .unwrap_or_else(|| "导入字体".to_string());

    Ok(ValidatedFont {
        path: target.to_path_buf(),
        extension,
        default_name,
    })
}

fn detect_font_format(header: &[u8]) -> Option<&'static str> {
    if header.starts_with(&[0x00, 0x01, 0x00, 0x00]) || header.starts_with(b"true") {
        return Some("ttf");
    }

    if header.starts_with(b"OTTO") {
        return Some("otf");
    }

    None
}

pub struct WriterFontService<'a> {
    pool: &'a SqlitePool,
    layout: &'a StorageLayout,
}

impl<'a> WriterFontService<'a> {
    pub fn new(pool: &'a SqlitePool, layout: &'a StorageLayout) -> Self {
        Self { pool, layout }
    }

    pub async fn list(&self) -> Result<Vec<WriterFont>, AppError> {
        WriterFontRepository::new(self.pool).list().await
    }

    pub async fn import(
        &self,
        source_path: &str,
        name: Option<&str>,
    ) -> Result<WriterFont, AppError> {
        let validated =
            validate_font_source(source_path).map_err(|error| invalid(error.message()))?;
        let name = normalize_name(name.unwrap_or(&validated.default_name))?;
        let repository = WriterFontRepository::new(self.pool);
        let hash = FileStorageService::hash_file(&validated.path)
            .map_err(|_| invalid("读取字体文件失败"))?;

        if let Some(existing) = repository.get_by_hash(&hash).await? {
            if existing.name == name {
                return Ok(existing);
            }

            let mut tx = self.pool.begin().await?;
            WriterFontRepository::rename_in(&mut tx, &existing.id, &name).await?;
            tx.commit().await?;

            return ok_or_not_found(repository.get(&existing.id).await?);
        }

        ensure_disk_space(self.layout, &validated.path)?;

        let relative = format!("fonts/{}.{}", hash, validated.extension);
        let storage = FileStorageService::new(self.layout.clone());
        let outcome = storage
            .import_into_library(&validated.path, &relative)
            .map_err(|error| match &error {
                AppError::Io(io) if disk::is_disk_full(io) => invalid("磁盘空间不足，无法导入字体"),
                _ => invalid("复制字体文件失败"),
            })?;

        let font = WriterFont {
            id: Uuid::new_v4().to_string(),
            name,
            relative_path: outcome.relative_path.clone(),
            hash,
            format: validated.extension.to_string(),
            size_bytes: outcome.size_bytes as i64,
            created_at: Utc::now().to_rfc3339(),
        };

        let mut tx = self.pool.begin().await?;

        if let Err(error) = WriterFontRepository::create_in(&mut tx, &font).await {
            tx.rollback().await?;
            remove_in_library(self.layout, &outcome.relative_path);
            return Err(error);
        }

        tx.commit().await?;
        Ok(font)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = id.trim();

        if id.is_empty() || id.chars().count() > 64 {
            return Err(font_not_found());
        }

        let repository = WriterFontRepository::new(self.pool);
        let font = repository.get(id).await?.ok_or_else(font_not_found)?;
        let mut tx = self.pool.begin().await?;

        if !WriterFontRepository::delete_in(&mut tx, id).await? {
            tx.rollback().await?;
            return Err(font_not_found());
        }

        tx.commit().await?;

        if let Ok(path) = self.layout.resolve_in_library(&font.relative_path) {
            FileStorageService::new(self.layout.clone())
                .remove_or_queue(self.pool, &path, "writer_font_deleted")
                .await?;
        }

        Ok(())
    }
}

/// 导入字体不设固定大小上限，复制前按资料库所在磁盘的可用空间做预检查。
/// 拿不到可用空间时跳过（例如非 Windows 平台），由复制阶段的 IO 错误兜底。
fn ensure_disk_space(layout: &StorageLayout, source: &Path) -> Result<(), AppError> {
    let size = std::fs::metadata(source)
        .map(|metadata| metadata.len())
        .map_err(|_| invalid("读取字体文件失败"))?;

    if let Some(available) = disk::available_bytes(&layout.library_dir) {
        if size.saturating_add(DISK_SPACE_MARGIN_BYTES) > available {
            return Err(AppError::business(
                "WRITER_FONT_INVALID",
                "磁盘空间不足，无法导入字体",
            ));
        }
    }

    Ok(())
}

fn normalize_name(raw: &str) -> Result<String, AppError> {
    let name = raw.trim();

    if name.is_empty() {
        return Err(invalid("字体名称不能为空"));
    }

    if name.chars().count() > MAX_NAME_CHARS {
        return Err(invalid("字体名称不能超过 40 个字符"));
    }

    Ok(name.to_string())
}

fn remove_in_library(layout: &StorageLayout, relative: &str) {
    if let Ok(path) = layout.resolve_in_library(relative) {
        let _ = std::fs::remove_file(path);
    }
}

fn ok_or_not_found(font: Option<WriterFont>) -> Result<WriterFont, AppError> {
    font.ok_or_else(font_not_found)
}

fn font_not_found() -> AppError {
    AppError::business("WRITER_FONT_NOT_FOUND", "字体不存在或已删除")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_FONT_INVALID", message)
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

        let root = std::env::temp_dir().join(format!("ripple-fonts-{}", Uuid::new_v4()));
        let layout = StorageLayout::create(&root).expect("layout");
        (pool, layout)
    }

    fn write_font(dir: &Path, name: &str, header: &[u8]) -> PathBuf {
        let path = dir.join(name);
        std::fs::write(&path, header).expect("write font");
        path
    }

    #[test]
    fn detects_real_font_headers() {
        let dir = std::env::temp_dir().join(format!("ripple-font-detect-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("dir");

        let ttf = write_font(&dir, "sample.ttf", &[0x00, 0x01, 0x00, 0x00, 1, 2, 3, 4]);
        let otf = write_font(&dir, "sample.otf", b"OTTO1234");
        let fake = write_font(&dir, "fake.ttf", b"hello-world");

        assert_eq!(
            validate_font_source(&ttf.to_string_lossy())
                .expect("ttf")
                .extension,
            "ttf"
        );
        assert_eq!(
            validate_font_source(&otf.to_string_lossy())
                .expect("otf")
                .extension,
            "otf"
        );
        assert_eq!(
            validate_font_source(&fake.to_string_lossy()).unwrap_err(),
            FontSourceError::Unsupported
        );

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn imports_deduplicates_and_deletes_fonts() {
        let (pool, layout) = test_context().await;
        let source = write_font(&layout.root, "my-font.ttf", &[0x00, 0x01, 0x00, 0x00, 9]);
        let source_text = source.to_string_lossy().to_string();
        let service = WriterFontService::new(&pool, &layout);

        let first = service
            .import(&source_text, None)
            .await
            .expect("first import");
        assert_eq!(first.name, "my-font");
        assert!(layout
            .resolve_in_library(&first.relative_path)
            .expect("path")
            .exists());

        let duplicate = service
            .import(&source_text, Some("重命名字体"))
            .await
            .expect("duplicate import");
        assert_eq!(duplicate.id, first.id);
        assert_eq!(duplicate.name, "重命名字体");
        assert_eq!(service.list().await.expect("list").len(), 1);

        service.delete(&first.id).await.expect("delete");
        assert!(service.list().await.expect("list").is_empty());
        assert!(!layout
            .resolve_in_library(&first.relative_path)
            .expect("path")
            .exists());
    }

    #[tokio::test]
    async fn has_no_import_count_limit() {
        let (pool, layout) = test_context().await;
        let service = WriterFontService::new(&pool, &layout);

        for index in 0..8 {
            let source = write_font(
                &layout.root,
                &format!("font-{index}.ttf"),
                &[0x00, 0x01, 0x00, 0x00, index as u8],
            );
            service
                .import(&source.to_string_lossy(), None)
                .await
                .expect("import");
        }

        assert_eq!(service.list().await.expect("list").len(), 8);
    }
}
