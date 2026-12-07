use std::path::Path;

use crate::error::AppError;

const MAX_MARKDOWN_BYTES: u64 = 5 * 1024 * 1024;
const MAX_PATH_CHARS: usize = 4_096;

#[derive(Debug)]
pub struct MarkdownFile {
    pub filename: String,
    pub text: String,
}

#[derive(Debug)]
pub struct MarkdownExportResult {
    pub path: String,
    pub bytes: u64,
}

pub struct DocumentMarkdownService;

impl DocumentMarkdownService {
    pub fn read(path: &str) -> Result<MarkdownFile, AppError> {
        let target = validate_markdown_path(path, "读取")?;

        if !target.is_file() {
            return Err(read_error("Markdown 文件不存在"));
        }

        let metadata =
            std::fs::metadata(&target).map_err(|_| read_error("无法读取 Markdown 文件"))?;

        if metadata.len() > MAX_MARKDOWN_BYTES {
            return Err(read_error("Markdown 文件不能超过 5 MB"));
        }

        let bytes = std::fs::read(&target).map_err(|_| read_error("无法读取 Markdown 文件"))?;
        let text = String::from_utf8(bytes).map_err(|_| read_error("Markdown 文件必须是 UTF-8"))?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
        let filename = target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .ok_or_else(|| read_error("Markdown 文件名非法"))?;

        Ok(MarkdownFile { filename, text })
    }

    pub fn export(path: &str, markdown: &str) -> Result<MarkdownExportResult, AppError> {
        let target = validate_markdown_path(path, "导出")?;
        let parent = target
            .parent()
            .ok_or_else(|| export_error("导出目录不存在"))?;

        if !parent.is_dir() {
            return Err(export_error("导出目录不存在"));
        }

        if markdown.len() as u64 > MAX_MARKDOWN_BYTES {
            return Err(export_error("Markdown 内容不能超过 5 MB"));
        }

        std::fs::write(&target, markdown).map_err(|_| export_error("写入 Markdown 失败"))?;

        Ok(MarkdownExportResult {
            path: target.to_string_lossy().into_owned(),
            bytes: markdown.len() as u64,
        })
    }
}

fn validate_markdown_path(path: &str, action: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > MAX_PATH_CHARS {
        return Err(read_error(format!("{action}路径为空或过长")));
    }

    let target = Path::new(trimmed);
    let extension = target
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase());

    if !matches!(extension.as_deref(), Some("md") | Some("markdown")) {
        return Err(read_error(format!("{action}只支持 .md / .markdown 文件")));
    }

    Ok(target.to_path_buf())
}

fn read_error(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_MARKDOWN_INVALID", message)
}

fn export_error(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_EXPORT_FAILED", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_dir() -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("ripple-markdown-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        dir
    }

    #[test]
    fn reads_utf8_markdown_and_rejects_invalid_files() {
        let dir = temp_dir();
        let path = dir.join("sample.md");
        std::fs::write(&path, "\u{feff}# 标题\n\n正文").expect("write");

        let file = DocumentMarkdownService::read(&path.to_string_lossy()).expect("read");
        assert_eq!(file.filename, "sample.md");
        assert_eq!(file.text, "# 标题\n\n正文");

        let invalid = dir.join("sample.txt");
        std::fs::write(&invalid, "text").expect("write");
        let error =
            DocumentMarkdownService::read(&invalid.to_string_lossy()).expect_err("invalid ext");
        assert_eq!(error.code(), "DOCUMENT_MARKDOWN_INVALID");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exports_markdown_and_rejects_missing_parent() {
        let dir = temp_dir();
        let path = dir.join("export.md");

        let result =
            DocumentMarkdownService::export(&path.to_string_lossy(), "# 标题\n").expect("export");
        assert_eq!(result.bytes, 9);
        assert_eq!(std::fs::read_to_string(&path).expect("read"), "# 标题\n");

        let missing = dir.join("missing").join("export.md");
        let error = DocumentMarkdownService::export(&missing.to_string_lossy(), "text")
            .expect_err("missing parent");
        assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");

        let invalid = dir.join("export.txt");
        let error = DocumentMarkdownService::export(&invalid.to_string_lossy(), "text")
            .expect_err("invalid ext");
        assert_eq!(error.code(), "DOCUMENT_MARKDOWN_INVALID");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
