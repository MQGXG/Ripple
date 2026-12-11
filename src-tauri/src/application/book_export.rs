//! 书库单本导出：把资料库中托管的原文件复制到用户选择的位置。
//!
//! 不做格式转换，保证 EPUB / PDF / TXT / MD 原样导出。
//! 源路径只从数据库读取，避免前端传入任意路径。

use std::path::Path;

use sqlx::SqlitePool;

use crate::application::books::BookService;
use crate::application::export_file::{copy_atomic_with_code, validate_export_path_with_code};
use crate::error::AppError;
use crate::infrastructure::filesystem::layout::StorageLayout;

const READABLE_FORMATS: [&str; 4] = ["epub", "pdf", "txt", "md"];

pub struct ExportBookFileInput {
    pub book_id: String,
    pub path: String,
}

#[derive(Debug)]
pub struct ExportBookFileResult {
    pub path: String,
    pub bytes: u64,
}

pub struct BookExportService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> BookExportService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    pub async fn export_original(
        &self,
        input: ExportBookFileInput,
    ) -> Result<ExportBookFileResult, AppError> {
        let book_id = input.book_id.trim();

        if book_id.is_empty() || book_id.chars().count() > 64 {
            return Err(AppError::business("BOOK_NOT_FOUND", "书籍不存在"));
        }

        let service = BookService::new(self.pool);
        service.get(book_id).await?;
        let files = service.list_files(book_id).await?;
        let file = files
            .iter()
            .find(|file| READABLE_FORMATS.contains(&file.file_format.to_ascii_lowercase().as_str()))
            .ok_or_else(book_file_not_found)?;
        let format = file.file_format.to_ascii_lowercase();
        let target = validate_export_path_with_code(&input.path, &format, "BOOK_EXPORT_FAILED")?;

        ensure_outside_library(self.storage, &target)?;

        let source = self
            .storage
            .resolve_in_library(&file.relative_path)
            .map_err(|_| book_file_not_found())?;

        if !source.is_file() {
            return Err(book_file_not_found());
        }

        let bytes = copy_atomic_with_code(&source, &target, "BOOK_EXPORT_FAILED")?;

        Ok(ExportBookFileResult {
            path: target.to_string_lossy().into_owned(),
            bytes,
        })
    }
}

/// 拒绝把书籍导出到资料库内部，避免与托管文件互相覆盖。
fn ensure_outside_library(storage: &StorageLayout, target: &Path) -> Result<(), AppError> {
    let parent = target
        .parent()
        .ok_or_else(|| export_error("导出目录不存在"))?;
    let parent = std::fs::canonicalize(parent).map_err(|_| export_error("导出目录不存在"))?;
    let library =
        std::fs::canonicalize(&storage.library_dir).unwrap_or_else(|_| storage.library_dir.clone());

    if parent.starts_with(&library) {
        return Err(export_error("不能把书籍导出到资料库目录内"));
    }

    Ok(())
}

fn book_file_not_found() -> AppError {
    AppError::business("BOOK_FILE_NOT_FOUND", "书籍原文件不存在或已损坏")
}

fn export_error(message: impl Into<String>) -> AppError {
    AppError::business("BOOK_EXPORT_FAILED", message)
}

#[cfg(test)]
#[path = "book_export_tests.rs"]
mod tests;
