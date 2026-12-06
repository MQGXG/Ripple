use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::book::Book;
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

const MAX_COVER_BYTES: u64 = 10 * 1024 * 1024;

pub struct BookCoverService<'a> {
    pool: &'a SqlitePool,
    layout: &'a StorageLayout,
}

impl<'a> BookCoverService<'a> {
    pub fn new(pool: &'a SqlitePool, layout: &'a StorageLayout) -> Self {
        Self { pool, layout }
    }

    pub async fn set(&self, book_id: &str, source_path: &str) -> Result<Book, AppError> {
        let repository = BookRepository::new(self.pool);
        let mut book = repository.get(book_id).await?.ok_or_else(book_not_found)?;

        let (source, extension) = validate_cover_path(source_path)?;
        let relative = format!("covers/{}.{extension}", Uuid::new_v4());
        let storage = FileStorageService::new(self.layout.clone());

        storage
            .import_into_library(&source, &relative)
            .map_err(|_| invalid("复制封面失败"))?;

        let old = book.cover_path.replace(relative.clone());
        book.updated_at = Utc::now().to_rfc3339();

        if !repository.update(&book).await? {
            remove_in_library(self.layout, &relative);
            return Err(book_not_found());
        }

        if let Some(old) = old {
            if old != relative {
                remove_in_library(self.layout, &old);
            }
        }

        Ok(book)
    }

    pub async fn clear(&self, book_id: &str) -> Result<Book, AppError> {
        let repository = BookRepository::new(self.pool);
        let mut book = repository.get(book_id).await?.ok_or_else(book_not_found)?;

        let old = book.cover_path.take();
        book.updated_at = Utc::now().to_rfc3339();

        if !repository.update(&book).await? {
            return Err(book_not_found());
        }

        if let Some(old) = old {
            remove_in_library(self.layout, &old);
        }

        Ok(book)
    }
}

fn validate_cover_path(path: &str) -> Result<(PathBuf, &'static str), AppError> {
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

    if metadata.len() > MAX_COVER_BYTES {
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

fn remove_in_library(layout: &StorageLayout, relative: &str) {
    if let Ok(path) = layout.resolve_in_library(relative) {
        let _ = std::fs::remove_file(path);
    }
}

fn book_not_found() -> AppError {
    AppError::business("BOOK_NOT_FOUND", "书籍不存在或已删除")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("BOOK_COVER_INVALID", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::repositories::book_repository::BookRepository;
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
        let root = std::env::temp_dir().join(format!("ripple-covers-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    async fn seed_book(pool: &SqlitePool) {
        BookRepository::new(pool)
            .create(&Book {
                id: "book-1".to_string(),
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
                created_at: "2026-01-01T00:00:00Z".to_string(),
                updated_at: "2026-01-01T00:00:00Z".to_string(),
                deleted_at: None,
            })
            .await
            .expect("seed book");
    }

    #[tokio::test]
    async fn sets_replaces_and_clears_cover() {
        let pool = test_pool().await;
        seed_book(&pool).await;
        let layout = temp_layout();
        let service = BookCoverService::new(&pool, &layout);
        let source = layout.root.join("cover.png");
        std::fs::write(
            &source,
            [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0],
        )
        .expect("write image");

        let book = service
            .set("book-1", &source.to_string_lossy())
            .await
            .expect("set cover");
        let first = book.cover_path.expect("cover path");
        assert!(first.starts_with("covers/"));
        assert!(layout
            .resolve_in_library(&first)
            .expect("resolve")
            .is_file());

        let book = service
            .set("book-1", &source.to_string_lossy())
            .await
            .expect("replace cover");
        let second = book.cover_path.expect("cover path");
        assert_ne!(first, second);
        assert!(!layout
            .resolve_in_library(&first)
            .expect("resolve")
            .is_file());

        let book = service.clear("book-1").await.expect("clear cover");
        assert!(book.cover_path.is_none());
        assert!(!layout
            .resolve_in_library(&second)
            .expect("resolve")
            .is_file());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn rejects_invalid_cover_file() {
        let pool = test_pool().await;
        seed_book(&pool).await;
        let layout = temp_layout();
        let service = BookCoverService::new(&pool, &layout);
        let source = layout.root.join("not-image.png");
        std::fs::write(&source, b"hello").expect("write");

        let error = service
            .set("book-1", &source.to_string_lossy())
            .await
            .expect_err("invalid");
        assert_eq!(error.code(), "BOOK_COVER_INVALID");

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
