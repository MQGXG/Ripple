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

#[derive(Debug)]
pub struct MarkdownFolderFile {
    pub filename: String,
    pub markdown: String,
}

#[derive(Debug)]
pub struct MarkdownFolderExportResult {
    pub directory: String,
    pub files: usize,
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

    /// 读取用户选择的纯文本文件，用于码字台拖拽导入。
    pub fn read_text(path: &str) -> Result<MarkdownFile, AppError> {
        let target = validate_plain_text_path(path)?;

        if !target.is_file() {
            return Err(read_error("文本文件不存在"));
        }

        let metadata = std::fs::metadata(&target).map_err(|_| read_error("无法读取文本文件"))?;

        if metadata.len() > MAX_MARKDOWN_BYTES {
            return Err(read_error("文本文件不能超过 5 MB"));
        }

        let bytes = std::fs::read(&target).map_err(|_| read_error("无法读取文本文件"))?;
        let text = String::from_utf8(bytes).map_err(|_| read_error("文本文件必须是 UTF-8"))?;
        let text = text.strip_prefix('\u{feff}').unwrap_or(&text).to_string();
        let filename = target
            .file_name()
            .map(|name| name.to_string_lossy().into_owned())
            .ok_or_else(|| read_error("文本文件名非法"))?;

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

    /// 导出纯文本；只接受 .txt，内容上限与 Markdown 相同。
    pub fn export_text(path: &str, text: &str) -> Result<MarkdownExportResult, AppError> {
        let target = validate_text_export_path(path)?;
        let parent = target
            .parent()
            .ok_or_else(|| export_error("导出目录不存在"))?;

        if !parent.is_dir() {
            return Err(export_error("导出目录不存在"));
        }

        if text.len() as u64 > MAX_MARKDOWN_BYTES {
            return Err(export_error("文本内容不能超过 5 MB"));
        }

        std::fs::write(&target, text).map_err(|_| export_error("写入文本文件失败"))?;

        Ok(MarkdownExportResult {
            path: target.to_string_lossy().into_owned(),
            bytes: text.len() as u64,
        })
    }

    /// 将多章 Markdown 写入用户选择的目录下的作品子目录。
    pub fn export_folder(
        directory: &str,
        folder_name: &str,
        files: &[MarkdownFolderFile],
    ) -> Result<MarkdownFolderExportResult, AppError> {
        let base = validate_export_directory(directory)?;
        let folder_name = validate_folder_name(folder_name)?;

        if files.is_empty() {
            return Err(export_error("没有可导出的章节"));
        }

        if files.len() > 5_000 {
            return Err(export_error("一次最多导出 5000 个章节文件"));
        }

        let mut seen = std::collections::HashSet::new();
        let mut total = 0u64;

        for file in files {
            let filename = validate_export_filename(&file.filename)?;

            if !seen.insert(filename.to_ascii_lowercase()) {
                return Err(export_error(format!("导出文件名重复：{filename}")));
            }

            if file.markdown.len() as u64 > MAX_MARKDOWN_BYTES {
                return Err(export_error(format!("章节「{filename}」超过 5 MB")));
            }

            total += file.markdown.len() as u64;
        }

        if total > 200 * 1024 * 1024 {
            return Err(export_error("导出内容总大小超过 200 MB"));
        }

        let target_dir = base.join(&folder_name);
        std::fs::create_dir_all(&target_dir).map_err(|_| export_error("无法创建导出目录"))?;

        for file in files {
            let filename = validate_export_filename(&file.filename)?;
            std::fs::write(target_dir.join(filename), &file.markdown)
                .map_err(|_| export_error("写入 Markdown 失败"))?;
        }

        Ok(MarkdownFolderExportResult {
            directory: target_dir.to_string_lossy().into_owned(),
            files: files.len(),
            bytes: total,
        })
    }
}

fn validate_export_directory(directory: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = directory.trim();

    if trimmed.is_empty() || trimmed.chars().count() > MAX_PATH_CHARS {
        return Err(export_error("导出目录为空或过长"));
    }

    let target = Path::new(trimmed);

    if !target.is_absolute() || !target.is_dir() {
        return Err(export_error("导出目录不存在"));
    }

    Ok(target.to_path_buf())
}

fn validate_folder_name(name: &str) -> Result<String, AppError> {
    let name = name.trim();

    if name.is_empty() || name.chars().count() > 100 {
        return Err(export_error("作品目录名为空或过长"));
    }

    if name.chars().any(|ch| {
        ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
    }) || name == "."
        || name == ".."
    {
        return Err(export_error("作品目录名包含非法字符"));
    }

    Ok(name.to_string())
}

fn validate_export_filename(filename: &str) -> Result<String, AppError> {
    let filename = filename.trim();

    if filename.is_empty() || filename.chars().count() > 200 {
        return Err(export_error("章节文件名为空或过长"));
    }

    let target = Path::new(filename);
    let extension = target
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase());

    if !matches!(extension.as_deref(), Some("md") | Some("markdown")) {
        return Err(export_error("章节文件只支持 .md / .markdown"));
    }

    if filename.chars().any(|ch| ch.is_control())
        || filename.contains('/')
        || filename.contains('\\')
        || filename == "."
        || filename == ".."
    {
        return Err(export_error("章节文件名包含非法字符"));
    }

    Ok(filename.to_string())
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

fn validate_plain_text_path(path: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > MAX_PATH_CHARS {
        return Err(read_error("文本路径为空或过长"));
    }

    let target = Path::new(trimmed);
    let extension = target
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase());

    if !matches!(extension.as_deref(), Some("txt")) {
        return Err(read_error("只支持 .txt 文本文件"));
    }

    Ok(target.to_path_buf())
}

fn validate_text_export_path(path: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > MAX_PATH_CHARS {
        return Err(export_error("导出路径为空或过长"));
    }

    let target = Path::new(trimmed);
    let extension = target
        .extension()
        .map(|extension| extension.to_string_lossy().to_ascii_lowercase());

    if !matches!(extension.as_deref(), Some("txt")) {
        return Err(export_error("只支持导出 .txt 文件"));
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

    #[test]
    fn exports_plain_text_and_rejects_invalid_extension() {
        let dir = temp_dir();
        let path = dir.join("chapter.txt");
        let text = "第一段\n第二段";

        let result = DocumentMarkdownService::export_text(&path.to_string_lossy(), text)
            .expect("export text");
        assert_eq!(result.bytes, 19);
        assert_eq!(std::fs::read_to_string(&path).expect("read"), text);

        let invalid = dir.join("chapter.md");
        let error = DocumentMarkdownService::export_text(&invalid.to_string_lossy(), text)
            .expect_err("invalid ext");
        assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");

        let missing = dir.join("missing").join("chapter.txt");
        let error = DocumentMarkdownService::export_text(&missing.to_string_lossy(), text)
            .expect_err("missing parent");
        assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reads_plain_text_for_writer_import() {
        let dir = temp_dir();
        let path = dir.join("sample.txt");
        std::fs::write(&path, "第一段\r\n第二段").expect("write");

        let file = DocumentMarkdownService::read_text(&path.to_string_lossy()).expect("read");
        assert_eq!(file.filename, "sample.txt");
        assert_eq!(file.text, "第一段\r\n第二段");

        let invalid = dir.join("sample.md");
        std::fs::write(&invalid, "text").expect("write");
        let error = DocumentMarkdownService::read_text(&invalid.to_string_lossy())
            .expect_err("invalid ext");
        assert_eq!(error.code(), "DOCUMENT_MARKDOWN_INVALID");

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn exports_chapters_into_a_work_folder() {
        let dir = temp_dir();
        let files = vec![
            MarkdownFolderFile {
                filename: "0001-第一章.md".to_string(),
                markdown: "# 第一章\n".to_string(),
            },
            MarkdownFolderFile {
                filename: "0002-第二章.md".to_string(),
                markdown: "# 第二章\n".to_string(),
            },
        ];

        let result =
            DocumentMarkdownService::export_folder(&dir.to_string_lossy(), "山河故人", &files)
                .expect("export folder");

        assert_eq!(result.files, 2);
        assert!(std::path::Path::new(&result.directory).is_dir());
        assert_eq!(
            std::fs::read_to_string(std::path::Path::new(&result.directory).join("0001-第一章.md"))
                .expect("read"),
            "# 第一章\n"
        );

        let error =
            DocumentMarkdownService::export_folder(&dir.to_string_lossy(), "../逃逸", &files)
                .expect_err("invalid folder");
        assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
