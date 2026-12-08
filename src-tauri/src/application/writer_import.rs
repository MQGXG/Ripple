use chrono::Utc;
use serde_json::Value;
use sqlx::SqlitePool;
use std::path::Path;
use uuid::Uuid;

use crate::domain::document::{count_words, document_text, Document, DocumentVersion};
use crate::domain::writer_work::WriterWork;
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::database::repositories::document_version_repository::DocumentVersionRepository;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;
use crate::infrastructure::parsers::docx::parse_docx;
use crate::infrastructure::parsers::parse_epub_content;
use crate::infrastructure::parsers::txt::{is_heading, parse_text};

const MAX_IMPORT_CHAPTERS: usize = 5_000;
const MAX_WORK_TITLE_CHARS: usize = 40;
const MAX_AUTHOR_CHARS: usize = 40;
const MAX_DESCRIPTION_CHARS: usize = 600;
const MAX_CHAPTER_TITLE_CHARS: usize = 200;
const MAX_JSON_BYTES: usize = 10 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 2_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportTextFormat {
    Plain,
    Markdown,
}

impl ImportTextFormat {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Plain => "plain",
            Self::Markdown => "markdown",
        }
    }
}

#[derive(Debug, Clone)]
pub struct WriterImportChapterPreview {
    pub title: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct WriterImportPreview {
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub format: ImportTextFormat,
    pub chapters: Vec<WriterImportChapterPreview>,
    pub warnings: Vec<String>,
}

pub struct WriterImportCommitChapter {
    pub title: String,
    pub content_json: Value,
}

pub struct WriterImportCommitInput {
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub chapters: Vec<WriterImportCommitChapter>,
}

#[derive(Debug, Clone)]
pub struct WriterImportResult {
    pub work_id: String,
    pub title: String,
    pub chapters: usize,
}

pub struct WriterImportService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WriterImportService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    /// 解析 TXT / Markdown / EPUB，返回章节预览与文本，由前端转换成 TipTap 后再 commit。
    pub fn prepare(&self, path: &str) -> Result<WriterImportPreview, AppError> {
        let target = validate_import_path(path)?;

        if extension_of(&target) == "epub" {
            return Self::prepare_epub(&target);
        }

        if extension_of(&target) == "docx" {
            return Self::prepare_docx(&target);
        }

        let parsed = parse_text(&target)?;
        let format = if extension_of(&target) == "md" {
            ImportTextFormat::Markdown
        } else {
            ImportTextFormat::Plain
        };

        let chapters = if format == ImportTextFormat::Markdown {
            split_markdown(&parsed.text)
        } else {
            split_plain_text(&parsed.text, &parsed.chapters)
        };

        if chapters.is_empty() {
            return Err(import_error("文件没有可导入的正文"));
        }

        let mut warnings = Vec::new();

        if chapters.len() > MAX_IMPORT_CHAPTERS {
            warnings.push(format!(
                "章节数超过 {MAX_IMPORT_CHAPTERS}，仅导入前 {MAX_IMPORT_CHAPTERS} 章。"
            ));
        }

        Ok(WriterImportPreview {
            title: parsed.title,
            author: if parsed.authors.is_empty() {
                None
            } else {
                Some(parsed.authors.join("、"))
            },
            description: parsed.description,
            format,
            chapters: chapters
                .into_iter()
                .take(MAX_IMPORT_CHAPTERS)
                .map(|(title, text)| WriterImportChapterPreview { title, text })
                .collect(),
            warnings,
        })
    }

    /// 解析 EPUB 正文；图片和复杂样式由解析层降级为 warning。
    fn prepare_epub(path: &Path) -> Result<WriterImportPreview, AppError> {
        let parsed = parse_epub_content(path).map_err(|error| import_error(error.to_string()))?;

        if parsed.chapters.is_empty() {
            return Err(import_error("EPUB 没有可导入的正文"));
        }

        Ok(WriterImportPreview {
            title: parsed.title,
            author: if parsed.authors.is_empty() {
                None
            } else {
                Some(parsed.authors.join("、"))
            },
            description: parsed.description,
            format: ImportTextFormat::Plain,
            chapters: parsed
                .chapters
                .into_iter()
                .take(MAX_IMPORT_CHAPTERS)
                .map(|chapter| WriterImportChapterPreview {
                    title: chapter.title,
                    text: chapter.text,
                })
                .collect(),
            warnings: parsed.warnings,
        })
    }

    /// 解析 DOCX；正文转成 Markdown 后由前端转 TipTap。
    fn prepare_docx(path: &Path) -> Result<WriterImportPreview, AppError> {
        let parsed = parse_docx(path).map_err(|error| import_error(error.to_string()))?;

        if parsed.chapters.is_empty() {
            return Err(import_error("DOCX 没有可导入的正文"));
        }

        Ok(WriterImportPreview {
            title: parsed.title,
            author: if parsed.authors.is_empty() {
                None
            } else {
                Some(parsed.authors.join("、"))
            },
            description: None,
            format: ImportTextFormat::Markdown,
            chapters: parsed
                .chapters
                .into_iter()
                .take(MAX_IMPORT_CHAPTERS)
                .map(|chapter| WriterImportChapterPreview {
                    title: chapter.title,
                    text: chapter.markdown,
                })
                .collect(),
            warnings: parsed.warnings,
        })
    }

    /// 在一个事务内创建作品、章节与初始版本；任一步失败整体回滚。
    pub async fn commit(
        &self,
        input: WriterImportCommitInput,
    ) -> Result<WriterImportResult, AppError> {
        if input.chapters.is_empty() {
            return Err(import_error("没有可导入的章节"));
        }

        if input.chapters.len() > MAX_IMPORT_CHAPTERS {
            return Err(import_error(format!(
                "章节数不能超过 {MAX_IMPORT_CHAPTERS}"
            )));
        }

        let title = normalize_work_title(&input.title);
        let author = normalize_optional_text(input.author, MAX_AUTHOR_CHARS);
        let description = normalize_optional_text(input.description, MAX_DESCRIPTION_CHARS);
        let now = Utc::now().to_rfc3339();
        let work_id = Uuid::new_v4().to_string();

        let mut tx = self.pool.begin().await?;
        let sort_order = WriterWorkRepository::next_sort_order_in(&mut tx).await?;

        let work = WriterWork {
            id: work_id.clone(),
            title: title.clone(),
            author,
            description,
            cover_path: None,
            group_id: None,
            sort_order,
            hidden_at: None,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
        };

        WriterWorkRepository::create_in(&mut tx, &work).await?;

        let chapter_count = input.chapters.len();

        for (index, chapter) in input.chapters.into_iter().enumerate() {
            let chapter_title = normalize_chapter_title(chapter.title, index);
            let (content_json, content_text, word_count) =
                normalize_chapter_content(chapter.content_json)?;

            let document = Document {
                id: Uuid::new_v4().to_string(),
                work_id: Some(work_id.clone()),
                folder_id: None,
                title: chapter_title,
                content_json: content_json.clone(),
                content_text: content_text.clone(),
                word_count,
                revision: 0,
                sort_order: index as i64,
                created_at: now.clone(),
                updated_at: now.clone(),
                deleted_at: None,
            };

            DocumentRepository::create_in(&mut tx, &document).await?;

            let version = DocumentVersion {
                id: Uuid::new_v4().to_string(),
                document_id: document.id,
                version_number: 1,
                content_json,
                content_text,
                change_summary: Some("初始版本".to_string()),
                created_at: now.clone(),
            };

            DocumentVersionRepository::create_in(&mut tx, &version).await?;
        }

        tx.commit().await?;

        Ok(WriterImportResult {
            work_id,
            title,
            chapters: chapter_count,
        })
    }
}

fn validate_import_path(path: &str) -> Result<std::path::PathBuf, AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() {
        return Err(import_error("导入路径为空"));
    }

    let target = Path::new(trimmed);
    let extension = extension_of(target);

    if !matches!(
        extension.as_str(),
        "txt" | "md" | "markdown" | "epub" | "docx"
    ) {
        return Err(import_error("写作导入目前支持 TXT / MD / EPUB / DOCX"));
    }

    Ok(target.to_path_buf())
}

fn extension_of(path: &Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

/// TXT / Markdown 的章节正文：跳过标题行，保留标题到下一章之间的内容。
fn split_plain_text(
    text: &str,
    chapters: &[crate::infrastructure::parsers::txt::ParsedTextChapter],
) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();

    if chapters.is_empty() {
        return vec![("全文".to_string(), text.to_string())];
    }

    chapters
        .iter()
        .enumerate()
        .map(|(index, chapter)| {
            let start = chapter.line_index.min(lines.len());
            let end = chapters
                .get(index + 1)
                .map(|next| next.line_index)
                .unwrap_or(lines.len())
                .min(lines.len());
            let body_start = if chapter.title == "全文" {
                start
            } else {
                (start + 1).min(end)
            };

            (
                chapter.title.clone(),
                lines[body_start..end].join("\n").trim().to_string(),
            )
        })
        .collect()
}

/// Markdown 额外把 `#` / `##` 标题当作章节边界，正文仍保留 Markdown 原文。
fn split_markdown(text: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut starts = Vec::new();

    for (index, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if trimmed.starts_with("# ") || trimmed.starts_with("## ") || is_heading(trimmed) {
            starts.push(index);
        }
    }

    if starts.is_empty() {
        return vec![("全文".to_string(), text.to_string())];
    }

    starts
        .iter()
        .enumerate()
        .map(|(index, start)| {
            let end = starts
                .get(index + 1)
                .copied()
                .unwrap_or(lines.len())
                .min(lines.len());
            let title = lines[*start]
                .trim()
                .trim_start_matches('#')
                .trim()
                .to_string();
            let body_start = (*start + 1).min(end);

            (
                if title.is_empty() {
                    format!("第 {} 章", index + 1)
                } else {
                    title
                },
                lines[body_start..end].join("\n").trim().to_string(),
            )
        })
        .collect()
}

fn normalize_work_title(value: &str) -> String {
    let title = value.trim();
    let title: String = title.chars().take(MAX_WORK_TITLE_CHARS).collect();

    if title.is_empty() {
        "导入的作品".to_string()
    } else {
        title
    }
}

fn normalize_optional_text(value: Option<String>, max_chars: usize) -> Option<String> {
    let value = value?;
    let value = value.trim();
    let value: String = value.chars().take(max_chars).collect();

    if value.is_empty() {
        None
    } else {
        Some(value)
    }
}

fn normalize_chapter_title(value: String, index: usize) -> String {
    let title = value.trim();
    let title: String = title.chars().take(MAX_CHAPTER_TITLE_CHARS).collect();

    if title.is_empty() {
        format!("第 {} 章", index + 1)
    } else {
        title
    }
}

fn normalize_chapter_content(value: Value) -> Result<(String, String, i64), AppError> {
    value
        .as_object()
        .ok_or_else(|| import_error("章节内容必须是 JSON 对象"))?;

    if value.get("type").and_then(Value::as_str) != Some("doc") {
        return Err(import_error("章节内容根节点必须是 doc"));
    }

    if let Some(content) = value.get("content") {
        if !content.is_array() {
            return Err(import_error("章节内容 content 必须是数组"));
        }
    }

    let content_json =
        serde_json::to_string(&value).map_err(|_| import_error("章节内容不是合法 JSON"))?;

    if content_json.len() > MAX_JSON_BYTES {
        return Err(import_error("单章内容不能超过 10 MB"));
    }

    let content_text = document_text(&value);

    if content_text.chars().count() > MAX_TEXT_CHARS {
        return Err(import_error("单章正文不能超过 200 万字符"));
    }

    let word_count = count_words(&content_text);

    Ok((content_json, content_text, word_count))
}

fn import_error(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_IMPORT_FAILED", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use sqlx::sqlite::SqlitePoolOptions;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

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

    fn temp_text(contents: &str) -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("ripple-import-{}.txt", Uuid::new_v4()));
        std::fs::write(&path, contents).expect("write");
        path
    }

    fn content(text: &str) -> Value {
        json!({
            "type": "doc",
            "content": [{
                "type": "paragraph",
                "content": [{ "type": "text", "text": text }]
            }]
        })
    }

    #[tokio::test]
    async fn prepares_txt_with_metadata_and_chapter_bodies() {
        let pool = test_pool().await;
        let path = temp_text("书名：龙族\n作者：江南\n第1章 开始\n正文一\n第2章 继续\n正文二\n");

        let preview = WriterImportService::new(&pool)
            .prepare(&path.to_string_lossy())
            .expect("prepare");

        assert_eq!(preview.title, "龙族");
        assert_eq!(preview.author.as_deref(), Some("江南"));
        assert_eq!(preview.format, ImportTextFormat::Plain);
        assert_eq!(preview.chapters.len(), 2);
        assert_eq!(preview.chapters[0].title, "第1章 开始");
        assert_eq!(preview.chapters[0].text, "正文一");
        assert_eq!(preview.chapters[1].text, "正文二");

        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn prepares_markdown_headings_as_chapters() {
        let pool = test_pool().await;
        let path = std::env::temp_dir().join(format!("ripple-import-{}.md", Uuid::new_v4()));
        std::fs::write(&path, "# 第一章\n\n正文一\n\n## 第二章\n\n**正文二**\n").expect("write");

        let preview = WriterImportService::new(&pool)
            .prepare(&path.to_string_lossy())
            .expect("prepare");

        assert_eq!(preview.format, ImportTextFormat::Markdown);
        assert_eq!(preview.chapters.len(), 2);
        assert_eq!(preview.chapters[0].title, "第一章");
        assert_eq!(preview.chapters[0].text, "正文一");
        assert_eq!(preview.chapters[1].title, "第二章");
        assert_eq!(preview.chapters[1].text, "**正文二**");

        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn prepares_gb18030_text() {
        let pool = test_pool().await;
        let path = std::env::temp_dir().join(format!("ripple-import-{}.txt", Uuid::new_v4()));
        let (encoded, _, _) = encoding_rs::GB18030.encode("书名：测试书\n第1章 开始\n正文\n");
        std::fs::write(&path, encoded.as_ref()).expect("write");

        let preview = WriterImportService::new(&pool)
            .prepare(&path.to_string_lossy())
            .expect("prepare");

        assert_eq!(preview.title, "测试书");
        assert_eq!(preview.chapters[0].text, "正文");

        let _ = std::fs::remove_file(path);
    }

    fn temp_epub() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("ripple-import-{}.epub", Uuid::new_v4()));
        let file = std::fs::File::create(&path).expect("epub file");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let entries = [
            (
                "META-INF/container.xml",
                r#"<?xml version="1.0"?>
<container version="1.0" xmlns="urn:oasis:names:tc:opendocument:xmlns:container">
  <rootfiles>
    <rootfile full-path="OEBPS/content.opf" media-type="application/oebps-package+xml"/>
  </rootfiles>
</container>"#,
            ),
            (
                "OEBPS/content.opf",
                r#"<?xml version="1.0"?>
<package version="3.0" xmlns="http://www.idpf.org/2007/opf">
  <metadata xmlns:dc="http://purl.org/dc/elements/1.1/">
    <dc:title>EPUB 测试</dc:title>
    <dc:creator>作者</dc:creator>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine><itemref idref="ch1"/></spine>
</package>"#,
            ),
            (
                "OEBPS/nav.xhtml",
                r#"<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops"><body>
<nav epub:type="toc"><ol><li><a href="ch1.xhtml">第一章</a></li></ol></nav>
</body></html>"#,
            ),
            (
                "OEBPS/ch1.xhtml",
                "<html><body><h1>第一章</h1><p>正文一</p></body></html>",
            ),
        ];

        for (name, content) in entries {
            writer.start_file(name, options).expect("zip entry");
            writer.write_all(content.as_bytes()).expect("write entry");
        }

        writer.finish().expect("finish zip");
        path
    }

    fn temp_docx() -> std::path::PathBuf {
        let path = std::env::temp_dir().join(format!("ripple-import-{}.docx", Uuid::new_v4()));
        let file = std::fs::File::create(&path).expect("docx file");
        let mut writer = ZipWriter::new(file);
        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
        let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:pPr><w:pStyle w:val="Heading1"/></w:pPr><w:r><w:t>第一章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文一</w:t></w:r></w:p>
  </w:body>
</w:document>"#;
        let core = r#"<?xml version="1.0" encoding="UTF-8"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties"
  xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:title>Word 测试</dc:title>
  <dc:creator>作者</dc:creator>
</cp:coreProperties>"#;

        for (name, content) in [("word/document.xml", document), ("docProps/core.xml", core)] {
            writer.start_file(name, options).expect("zip entry");
            writer.write_all(content.as_bytes()).expect("write entry");
        }

        writer.finish().expect("finish zip");
        path
    }

    #[tokio::test]
    async fn prepares_epub_content() {
        let pool = test_pool().await;
        let path = temp_epub();

        let preview = WriterImportService::new(&pool)
            .prepare(&path.to_string_lossy())
            .expect("prepare epub");

        assert_eq!(preview.title, "EPUB 测试");
        assert_eq!(preview.author.as_deref(), Some("作者"));
        assert_eq!(preview.format, ImportTextFormat::Plain);
        assert_eq!(preview.chapters.len(), 1);
        assert_eq!(preview.chapters[0].title, "第一章");
        assert_eq!(preview.chapters[0].text, "正文一");

        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn prepares_docx_content_as_markdown() {
        let pool = test_pool().await;
        let path = temp_docx();

        let preview = WriterImportService::new(&pool)
            .prepare(&path.to_string_lossy())
            .expect("prepare docx");

        assert_eq!(preview.title, "Word 测试");
        assert_eq!(preview.author.as_deref(), Some("作者"));
        assert_eq!(preview.format, ImportTextFormat::Markdown);
        assert_eq!(preview.chapters.len(), 1);
        assert_eq!(preview.chapters[0].title, "第一章");
        assert_eq!(preview.chapters[0].text, "正文一");

        let _ = std::fs::remove_file(path);
    }

    #[tokio::test]
    async fn commits_work_chapters_and_initial_versions() {
        let pool = test_pool().await;
        let service = WriterImportService::new(&pool);

        let result = service
            .commit(WriterImportCommitInput {
                title: "龙族".to_string(),
                author: Some("江南".to_string()),
                description: None,
                chapters: vec![
                    WriterImportCommitChapter {
                        title: "第1章".to_string(),
                        content_json: content("正文一"),
                    },
                    WriterImportCommitChapter {
                        title: "第2章".to_string(),
                        content_json: content("正文二"),
                    },
                ],
            })
            .await
            .expect("commit");

        assert_eq!(result.chapters, 2);

        let (work_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM writer_works")
            .fetch_one(&pool)
            .await
            .expect("works");
        assert_eq!(work_count, 1);

        let rows: Vec<(String, i64, String, i64)> = sqlx::query_as(
            "SELECT title, sort_order, content_text, word_count FROM documents
             WHERE work_id = ? ORDER BY sort_order",
        )
        .bind(&result.work_id)
        .fetch_all(&pool)
        .await
        .expect("documents");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].0, "第1章");
        assert_eq!(rows[0].1, 0);
        assert_eq!(rows[0].2, "正文一");
        assert_eq!(rows[0].3, 3);
        assert_eq!(rows[1].1, 1);

        let (version_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM document_versions")
            .fetch_one(&pool)
            .await
            .expect("versions");
        assert_eq!(version_count, 2);
    }

    #[tokio::test]
    async fn rolls_back_when_a_chapter_is_invalid() {
        let pool = test_pool().await;
        let service = WriterImportService::new(&pool);

        let error = service
            .commit(WriterImportCommitInput {
                title: "坏作品".to_string(),
                author: None,
                description: None,
                chapters: vec![
                    WriterImportCommitChapter {
                        title: "第1章".to_string(),
                        content_json: content("正文"),
                    },
                    WriterImportCommitChapter {
                        title: "第2章".to_string(),
                        content_json: json!({}),
                    },
                ],
            })
            .await
            .expect_err("invalid chapter");

        assert_eq!(error.code(), "WRITER_IMPORT_FAILED");

        let (work_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM writer_works")
            .fetch_one(&pool)
            .await
            .expect("works");
        let (document_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM documents")
            .fetch_one(&pool)
            .await
            .expect("documents");
        assert_eq!(work_count, 0);
        assert_eq!(document_count, 0);
    }
}
