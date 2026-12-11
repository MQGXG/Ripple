//! 文件导出的共用能力：路径校验、原子写入与错误映射。
//!
//! DOCX 与 EPUB 导出都需要先写同目录临时文件再替换目标，
//! 避免写入失败时留下半截文件。

use std::path::{Path, PathBuf};

use crate::error::AppError;

const MAX_PATH_CHARS: usize = 4_096;

/// 校验导出路径：非空、长度受限、扩展名匹配、父目录存在。
pub fn validate_export_path(path: &str, extension: &str) -> Result<PathBuf, AppError> {
    validate_export_path_with_code(path, extension, "DOCUMENT_EXPORT_FAILED")
}

/// 校验导出路径，并指定失败时的业务错误码。
pub fn validate_export_path_with_code(
    path: &str,
    extension: &str,
    code: &'static str,
) -> Result<PathBuf, AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() {
        return Err(export_error_with_code(code, "导出路径为空"));
    }

    if trimmed.chars().count() > MAX_PATH_CHARS {
        return Err(export_error_with_code(code, "导出路径过长"));
    }

    let target = PathBuf::from(trimmed);
    let actual = target
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    if actual != extension {
        return Err(export_error_with_code(
            code,
            format!("仅支持导出 .{extension} 文件"),
        ));
    }

    let parent = target
        .parent()
        .ok_or_else(|| export_error_with_code(code, "导出目录不存在"))?;

    if !parent.is_dir() {
        return Err(export_error_with_code(code, "导出目录不存在"));
    }

    Ok(target)
}

/// 先写同目录临时文件，再替换目标文件，避免失败时留下半截文件。
pub fn write_atomic(target: &Path, bytes: &[u8]) -> Result<(), AppError> {
    let temp = temp_path(target);

    if let Err(error) = std::fs::write(&temp, bytes) {
        let _ = std::fs::remove_file(&temp);
        return Err(write_error(error));
    }

    replace_temp(&temp, target, "DOCUMENT_EXPORT_FAILED")
}

/// 复制文件并指定失败时的业务错误码。
pub fn copy_atomic_with_code(
    source: &Path,
    target: &Path,
    code: &'static str,
) -> Result<u64, AppError> {
    let temp = temp_path(target);
    let bytes = match std::fs::copy(source, &temp) {
        Ok(bytes) => bytes,
        Err(error) => {
            let _ = std::fs::remove_file(&temp);
            return Err(write_error_with_code(error, code));
        }
    };

    replace_temp(&temp, target, code)?;
    Ok(bytes)
}

fn temp_path(target: &Path) -> PathBuf {
    let extension = target
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or("tmp");
    target.with_extension(format!("{extension}.tmp-{}", uuid::Uuid::new_v4()))
}

fn replace_temp(temp: &Path, target: &Path, code: &'static str) -> Result<(), AppError> {
    if let Err(error) = std::fs::rename(temp, target) {
        // Windows 上目标已存在时 rename 会失败；先移除旧文件再重试。
        // 移除失败（例如文件被 Word 占用）时保留旧文件，直接返回错误。
        if !target.exists() {
            let _ = std::fs::remove_file(temp);
            return Err(write_error_with_code(error, code));
        }

        if let Err(remove_error) = std::fs::remove_file(target) {
            let _ = std::fs::remove_file(temp);
            return Err(write_error_with_code(remove_error, code));
        }

        if let Err(retry_error) = std::fs::rename(temp, target) {
            let _ = std::fs::remove_file(temp);
            return Err(write_error_with_code(retry_error, code));
        }
    }

    Ok(())
}

pub fn export_error(message: impl Into<String>) -> AppError {
    export_error_with_code("DOCUMENT_EXPORT_FAILED", message)
}

fn export_error_with_code(code: &'static str, message: impl Into<String>) -> AppError {
    AppError::business(code, message)
}

pub(crate) fn write_error(error: std::io::Error) -> AppError {
    write_error_with_code(error, "DOCUMENT_EXPORT_FAILED")
}

fn write_error_with_code(error: std::io::Error, code: &'static str) -> AppError {
    let message = match error.kind() {
        std::io::ErrorKind::PermissionDenied => {
            "没有写入权限，或目标文件正被其他程序占用".to_string()
        }
        std::io::ErrorKind::NotFound => "导出目录不存在".to_string(),
        _ if is_disk_full(&error) => "磁盘空间不足，无法写入文件".to_string(),
        _ => format!("写入文件失败：{error}"),
    };

    export_error_with_code(code, message)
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
