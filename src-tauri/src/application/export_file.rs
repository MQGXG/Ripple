//! 文件导出的共用能力：路径校验、原子写入与错误映射。
//!
//! DOCX 与 EPUB 导出都需要先写同目录临时文件再替换目标，
//! 避免写入失败时留下半截文件。

use std::path::{Path, PathBuf};

use crate::error::AppError;

const MAX_PATH_CHARS: usize = 4_096;

/// 校验导出路径：非空、长度受限、扩展名匹配、父目录存在。
pub fn validate_export_path(path: &str, extension: &str) -> Result<PathBuf, AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() {
        return Err(export_error("导出路径为空"));
    }

    if trimmed.chars().count() > MAX_PATH_CHARS {
        return Err(export_error("导出路径过长"));
    }

    let target = PathBuf::from(trimmed);
    let actual = target
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if actual != extension {
        return Err(export_error(format!("仅支持导出 .{extension} 文件")));
    }

    let parent = target
        .parent()
        .ok_or_else(|| export_error("导出目录不存在"))?;

    if !parent.is_dir() {
        return Err(export_error("导出目录不存在"));
    }

    Ok(target)
}

/// 先写同目录临时文件，再替换目标文件，避免失败时留下半截文件。
pub fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), AppError> {
    let extension = target
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("tmp");
    let temp = target.with_extension(format!("{extension}.tmp-{}", uuid::Uuid::new_v4()));

    if let Err(error) = std::fs::write(&temp, bytes) {
        let _ = std::fs::remove_file(&temp);
        return Err(write_error(error));
    }

    if let Err(error) = std::fs::rename(&temp, target) {
        // Windows 上目标已存在时 rename 会失败；先移除旧文件再重试。
        // 移除失败（例如文件被 Word 占用）时保留旧文件，直接返回错误。
        if !target.exists() {
            let _ = std::fs::remove_file(&temp);
            return Err(write_error(error));
        }

        if let Err(remove_error) = std::fs::remove_file(target) {
            let _ = std::fs::remove_file(&temp);
            return Err(write_error(remove_error));
        }

        if let Err(retry_error) = std::fs::rename(&temp, target) {
            let _ = std::fs::remove_file(&temp);
            return Err(write_error(retry_error));
        }
    }

    Ok(())
}

pub fn export_error(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_EXPORT_FAILED", message)
}

pub(crate) fn write_error(error: std::io::Error) -> AppError {
    let message = match error.kind() {
        std::io::ErrorKind::PermissionDenied => {
            "没有写入权限，或目标文件正被其他程序占用".to_string()
        }
        std::io::ErrorKind::NotFound => "导出目录不存在".to_string(),
        _ if is_disk_full(&error) => "磁盘空间不足，无法写入文件".to_string(),
        _ => format!("写入文件失败：{error}"),
    };

    export_error(message)
}

fn is_disk_full(error: &std::io::Error) -> bool {
    #[cfg(windows)]
    {
        matches!(error.raw_os_error(), Some(39) | Some(112))
    }
    #[cfg(not(windows))]
    {
        error.raw_os_error() == Some(28)
    }
}
