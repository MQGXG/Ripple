use std::collections::HashMap;
use std::path::Path;

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::book::{Book, BookChapter, BookFile};
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_file_repository::BookFileRepository;
use crate::infrastructure::database::repositories::book_import_repository::BookImportRepository;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::export::docx::image::ImageFormat;
use crate::infrastructure::export::epub::{self, EpubChapter, EpubDocument, MemoryImage};
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::{FileStorageService, StagedImport};
use crate::infrastructure::parsers::docx::{
    extract_docx_images, parse_docx_blocks, DocxBlocksChapter, DOCX_IMAGE_PLACEHOLDER_PREFIX,
};
use crate::infrastructure::parsers::{
    parse_epub, parse_text, ParsedChapter, ParsedEpub, ParsedText, ParsedTextChapter,
};

pub const MAX_IMPORT_BYTES: u64 = 200 * 1024 * 1024;
const MIME_EPUB: &str = "application/epub+zip";
const MIME_PDF: &str = "application/pdf";
const MIME_TEXT: &str = "text/plain; charset=utf-8";

#[derive(Debug, Clone)]
pub struct ImportProgress {
    pub processed: u64,
    pub total: Option<u64>,
    pub message: Option<String>,
}

pub type ImportReporter<'a> = dyn Fn(ImportProgress) + Send + Sync + 'a;

pub struct BookImportService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> BookImportService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    /// 按扩展名分派：EPUB 走 zip/OPF 解析，DOCX 走 OOXML 解析后转纯文本，
    /// TXT / Markdown 走文本解析。
    pub async fn import(
        &self,
        source: &Path,
        reporter: &ImportReporter<'_>,
    ) -> Result<Book, AppError> {
        let extension = extension_of(source);

        match extension.as_str() {
            "epub" => self.import_epub(source, reporter).await,
            "pdf" => self.import_pdf(source, reporter).await,
            "docx" => self.import_docx(source, reporter).await,
            "txt" | "md" => self.import_text(source, reporter).await,
            _ => Err(unsupported_format()),
        }
    }

    /// 导入单个 EPUB。
    ///
    /// 顺序：校验 → 哈希 → 去重 → 解析 → 复制到临时文件 → 提交文件 →
    /// 单事务写库。文件先于数据库提交，失败时清理文件，避免数据库
    /// 存在指向缺失文件的记录。
    pub async fn import_epub(
        &self,
        source: &Path,
        reporter: &ImportReporter<'_>,
    ) -> Result<Book, AppError> {
        validate_common(source)?;

        if extension_of(source) != "epub" {
            return Err(AppError::business(
                "BOOK_UNSUPPORTED_FORMAT",
                "EPUB 导入收到了非 EPUB 文件",
            ));
        }

        report(reporter, 5, "检查文件");

        let hash = FileStorageService::hash_file(source)?;
        report(reporter, 15, "计算文件指纹");
        self.ensure_not_duplicate(&hash).await?;

        report(reporter, 25, "解析元数据与目录");
        let parsed = parse_epub(source)?;

        let ParsedEpub {
            title,
            authors,
            language,
            description,
            publisher,
            published_at,
            chapters: parsed_chapters,
        } = parsed;

        report(reporter, 40, "准备导入");

        let book_id = Uuid::new_v4().to_string();
        let filename = sanitize_filename(source, "epub")?;
        let relative_path = format!("books/{book_id}/{filename}");
        let storage = FileStorageService::new(self.storage.clone());
        let staged = storage.stage_import(source, &relative_path)?;

        if staged.hash != hash {
            storage.discard_import(&staged);
            return Err(AppError::business(
                "BOOK_IMPORT_FAILED",
                "导入过程中文件发生变化，请重试",
            ));
        }

        report(reporter, 60, "复制到资料库");

        let now = Utc::now().to_rfc3339();
        let book = Book {
            id: book_id.clone(),
            title,
            subtitle: None,
            authors_json: serde_json::to_string(&authors)?,
            publisher,
            published_at,
            language,
            description,
            cover_path: None,
            source_format: "epub".to_string(),
            is_favorite: false,
            group_id: None,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
        };
        let file = BookFile {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.clone(),
            relative_path: staged.relative_path.clone(),
            original_filename: filename,
            file_format: "epub".to_string(),
            mime_type: Some(MIME_EPUB.to_string()),
            file_size: staged.size_bytes as i64,
            file_hash: staged.hash.clone(),
            imported_at: now,
        };
        let chapters = build_chapters(&book_id, &parsed_chapters);

        self.persist_staged(&book, &file, &chapters, &staged, reporter)
            .await?;
        Ok(book)
    }

    /// 导入 PDF。后端只校验文件头并托管原文件，页面渲染与页数由前端 pdf.js 负责。
    pub async fn import_pdf(
        &self,
        source: &Path,
        reporter: &ImportReporter<'_>,
    ) -> Result<Book, AppError> {
        validate_common(source)?;

        if extension_of(source) != "pdf" {
            return Err(AppError::business(
                "BOOK_UNSUPPORTED_FORMAT",
                "PDF 导入收到了非 PDF 文件",
            ));
        }

        validate_pdf_header(source)?;
        report(reporter, 5, "检查文件");

        let hash = FileStorageService::hash_file(source)?;
        report(reporter, 15, "计算文件指纹");
        self.ensure_not_duplicate(&hash).await?;
        report(reporter, 25, "准备导入");

        let book_id = Uuid::new_v4().to_string();
        let filename = sanitize_filename(source, "pdf")?;
        let relative_path = format!("books/{book_id}/{filename}");
        let storage = FileStorageService::new(self.storage.clone());
        let staged = storage.stage_import(source, &relative_path)?;

        if staged.hash != hash {
            storage.discard_import(&staged);
            return Err(AppError::business(
                "BOOK_IMPORT_FAILED",
                "导入过程中文件发生变化，请重试",
            ));
        }

        report(reporter, 60, "复制到资料库");

        let now = Utc::now().to_rfc3339();
        let title = source
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .unwrap_or_else(|| "未命名 PDF".to_string());

        let book = Book {
            id: book_id.clone(),
            title,
            subtitle: None,
            authors_json: "[]".to_string(),
            publisher: None,
            published_at: None,
            language: None,
            description: None,
            cover_path: None,
            source_format: "pdf".to_string(),
            is_favorite: false,
            group_id: None,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
        };
        let file = BookFile {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.clone(),
            relative_path: staged.relative_path.clone(),
            original_filename: filename,
            file_format: "pdf".to_string(),
            mime_type: Some(MIME_PDF.to_string()),
            file_size: staged.size_bytes as i64,
            file_hash: staged.hash.clone(),
            imported_at: now,
        };

        self.persist_staged(&book, &file, &[], &staged, reporter)
            .await?;
        Ok(book)
    }

    /// 导入 TXT / Markdown。
    ///
    /// 文本先解码并统一转换为 UTF-8，再写入资料库；去重基于归一化后的
    /// 文本内容，因此同一内容的不同编码会被识别为重复。
    pub async fn import_text(
        &self,
        source: &Path,
        reporter: &ImportReporter<'_>,
    ) -> Result<Book, AppError> {
        validate_common(source)?;

        let format = extension_of(source);

        if format != "txt" && format != "md" {
            return Err(unsupported_format());
        }

        report(reporter, 5, "检查文件");
        let parsed = parse_text(source)?;

        let ParsedText {
            title,
            authors,
            description,
            text,
            chapters: parsed_chapters,
        } = parsed;

        let bytes = text.as_bytes();
        let hash = FileStorageService::hash_bytes(bytes);
        report(reporter, 15, "计算文件指纹");
        self.ensure_not_duplicate(&hash).await?;

        report(reporter, 25, "准备导入");

        let book_id = Uuid::new_v4().to_string();
        let filename = sanitize_filename(source, &format)?;
        let relative_path = format!("books/{book_id}/{filename}");
        let storage = FileStorageService::new(self.storage.clone());
        let staged = storage.stage_bytes(bytes, &relative_path)?;
        report(reporter, 60, "写入资料库");

        let now = Utc::now().to_rfc3339();
        let book = Book {
            id: book_id.clone(),
            title,
            subtitle: None,
            authors_json: serde_json::to_string(&authors)?,
            publisher: None,
            published_at: None,
            language: None,
            description,
            cover_path: None,
            source_format: format.clone(),
            is_favorite: false,
            group_id: None,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
        };
        let file = BookFile {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.clone(),
            relative_path: staged.relative_path.clone(),
            original_filename: filename,
            file_format: format,
            mime_type: Some(MIME_TEXT.to_string()),
            file_size: staged.size_bytes as i64,
            file_hash: staged.hash.clone(),
            imported_at: now,
        };
        let chapters = build_text_chapters(&book_id, &parsed_chapters);

        self.persist_staged(&book, &file, &chapters, &staged, reporter)
            .await?;
        Ok(book)
    }

    /// 导入 DOCX：解析为块级结构后转换为 EPUB，交给现有 EPUB 阅读器。
    ///
    /// 保留标题层级、加粗 / 斜体 / 删除线、链接、列表、表格与图片；
    /// 字体、字号、颜色、对齐、分页等仍会丢失。与写作区导入共用同一个解析器，
    /// 但这里不经过 Markdown，也不改动写作区链路。
    pub async fn import_docx(
        &self,
        source: &Path,
        reporter: &ImportReporter<'_>,
    ) -> Result<Book, AppError> {
        validate_common(source)?;

        if extension_of(source) != "docx" {
            return Err(AppError::business(
                "BOOK_UNSUPPORTED_FORMAT",
                "DOCX 导入收到了非 DOCX 文件",
            ));
        }

        report(reporter, 5, "检查文件");
        // 用源文件哈希去重：生成的 EPUB 内含时间戳，字节不稳定，不能作为去重键。
        let hash = FileStorageService::hash_file(source)?;
        report(reporter, 15, "计算文件指纹");
        self.ensure_not_duplicate(&hash).await?;
        report(reporter, 25, "准备导入");

        let parsed = parse_docx_blocks(source)?;
        // 书库导入没有 warning 展示通道，解析警告仅用于诊断后丢弃。
        let _ = parsed.warnings;
        let images = docx_memory_images(source)?;
        let book_id = Uuid::new_v4().to_string();
        let chapters = build_docx_chapters(&book_id, &parsed.chapters);
        let document = EpubDocument {
            title: parsed.title.clone(),
            author: parsed.authors.first().cloned(),
            language: "zh-CN".to_string(),
            chapters: parsed
                .chapters
                .into_iter()
                .map(|chapter| EpubChapter {
                    title: chapter.title,
                    volume_title: chapter.volume_title,
                    blocks: chapter.blocks,
                })
                .collect(),
        };

        report(reporter, 45, "转换为 EPUB");
        let rendered =
            epub::render_for_reader(&document, self.storage, &images).map_err(|error| {
                if error.code() == "DOCUMENT_EXPORT_TOO_LARGE" {
                    AppError::business(
                        "BOOK_PARSE_FAILED",
                        "DOCX 转换为 EPUB 后超过 200 MB，请压缩图片后再试",
                    )
                } else {
                    AppError::business(
                        "BOOK_PARSE_FAILED",
                        format!("无法把 DOCX 转换为 EPUB：{error}"),
                    )
                }
            })?;

        // 托管文件是转换后的 EPUB，文件名同步换成 .epub，避免出现 `.docx.epub`。
        let filename = sanitize_filename(&source.with_extension("epub"), "epub")?;
        let relative_path = format!("books/{book_id}/{filename}");
        let storage = FileStorageService::new(self.storage.clone());
        let staged = storage.stage_bytes(&rendered.bytes, &relative_path)?;
        report(reporter, 75, "写入资料库");

        let now = Utc::now().to_rfc3339();
        let book = Book {
            id: book_id.clone(),
            title: parsed.title,
            subtitle: None,
            authors_json: serde_json::to_string(&parsed.authors)?,
            publisher: None,
            published_at: None,
            language: None,
            description: None,
            cover_path: None,
            source_format: "docx".to_string(),
            is_favorite: false,
            group_id: None,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
        };
        let file = BookFile {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.clone(),
            relative_path: staged.relative_path.clone(),
            original_filename: filename,
            file_format: "epub".to_string(),
            mime_type: Some(MIME_EPUB.to_string()),
            file_size: staged.size_bytes as i64,
            file_hash: hash,
            imported_at: now,
        };

        self.persist_staged(&book, &file, &chapters, &staged, reporter)
            .await?;
        Ok(book)
    }

    async fn persist_staged(
        &self,
        book: &Book,
        file: &BookFile,
        chapters: &[BookChapter],
        staged: &StagedImport,
        reporter: &ImportReporter<'_>,
    ) -> Result<(), AppError> {
        let storage = FileStorageService::new(self.storage.clone());

        if let Err(error) = storage.commit_import(staged) {
            storage.discard_import(staged);
            return Err(error);
        }

        report(reporter, 80, "写入书库");

        if let Err(error) = BookImportRepository::new(self.pool)
            .insert_import(book, file, chapters)
            .await
        {
            let _ = storage
                .remove_or_queue(self.pool, &staged.final_path, "import_db_failed")
                .await;
            return Err(error);
        }

        report(reporter, 100, "导入完成");
        Ok(())
    }

    async fn ensure_not_duplicate(&self, hash: &str) -> Result<(), AppError> {
        let Some(file) = BookFileRepository::new(self.pool)
            .find_any_by_hash(hash)
            .await?
        else {
            return Ok(());
        };

        if let Some(book) = BookRepository::new(self.pool)
            .get_any(&file.book_id)
            .await?
        {
            if book.deleted_at.is_some() {
                return Err(AppError::business(
                    "BOOK_IN_TRASH",
                    format!("《{}》在回收站中，请先恢复或彻底删除", book.title),
                ));
            }

            return Err(AppError::business(
                "BOOK_ALREADY_IMPORTED",
                format!("《{}》已在书库中", book.title),
            ));
        }

        Ok(())
    }
}

fn validate_common(source: &Path) -> Result<(), AppError> {
    let metadata = std::fs::metadata(source).map_err(|_| {
        AppError::business("BOOK_IMPORT_FAILED", "无法读取所选文件，请确认文件仍存在")
    })?;

    if !metadata.is_file() {
        return Err(AppError::business("BOOK_IMPORT_FAILED", "所选路径不是文件"));
    }

    if metadata.len() == 0 {
        return Err(AppError::business("BOOK_IMPORT_FAILED", "文件为空"));
    }

    if metadata.len() > MAX_IMPORT_BYTES {
        return Err(AppError::business(
            "BOOK_IMPORT_FAILED",
            format!("文件超过 {} MB 的导入上限", MAX_IMPORT_BYTES / 1024 / 1024),
        ));
    }

    Ok(())
}

fn extension_of(source: &Path) -> String {
    source
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

fn unsupported_format() -> AppError {
    AppError::business(
        "BOOK_UNSUPPORTED_FORMAT",
        "当前支持导入 EPUB、PDF、TXT、Markdown 与 Word（.docx）",
    )
}

fn validate_pdf_header(source: &Path) -> Result<(), AppError> {
    use std::io::Read;

    let mut file = std::fs::File::open(source)?;
    let mut header = [0u8; 5];

    file.read_exact(&mut header)
        .map_err(|_| AppError::business("BOOK_PARSE_FAILED", "PDF 文件过短或无法读取"))?;

    if &header != b"%PDF-" {
        return Err(AppError::business(
            "BOOK_PARSE_FAILED",
            "不是有效的 PDF 文件",
        ));
    }

    Ok(())
}

fn sanitize_filename(source: &Path, extension: &str) -> Result<String, AppError> {
    let name = source
        .file_name()
        .and_then(|value| value.to_str())
        .ok_or_else(|| AppError::business("BOOK_IMPORT_FAILED", "文件名无效"))?;

    let cleaned: String = name
        .chars()
        .map(|character| {
            if character.is_control()
                || matches!(
                    character,
                    '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*'
                )
            {
                '_'
            } else {
                character
            }
        })
        .collect();

    let mut trimmed = cleaned.trim().trim_end_matches(['.', ' ']).to_string();

    if trimmed.is_empty() {
        return Err(AppError::business("BOOK_IMPORT_FAILED", "文件名无效"));
    }

    if trimmed.chars().count() > 180 {
        trimmed = trimmed.chars().take(180).collect();
    }

    let suffix = format!(".{extension}");

    if !trimmed.to_ascii_lowercase().ends_with(&suffix) {
        trimmed.push_str(&suffix);
    }

    Ok(trimmed)
}

fn build_chapters(book_id: &str, parsed: &[ParsedChapter]) -> Vec<BookChapter> {
    let mut chapters = Vec::with_capacity(parsed.len());
    let mut stack: Vec<(usize, String)> = Vec::new();

    for (index, item) in parsed.iter().enumerate() {
        while stack.last().is_some_and(|(level, _)| *level >= item.level) {
            stack.pop();
        }

        let parent_id = stack.last().map(|(_, id)| id.clone());
        let id = Uuid::new_v4().to_string();

        chapters.push(BookChapter {
            id: id.clone(),
            book_id: book_id.to_string(),
            parent_id,
            title: item.title.clone(),
            href: item.href.clone(),
            order_index: index as i64,
        });

        stack.push((item.level, id));
    }

    chapters
}

fn build_text_chapters(book_id: &str, parsed: &[ParsedTextChapter]) -> Vec<BookChapter> {
    parsed
        .iter()
        .enumerate()
        .map(|(index, chapter)| BookChapter {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.to_string(),
            parent_id: None,
            title: chapter.title.clone(),
            href: Some(format!("line:{}", chapter.line_index)),
            order_index: index as i64,
        })
        .collect()
}

/// DOCX 章节标题来自 Word 标题样式，没有行号。
/// EPUB 阅读器使用书内 nav 目录，这里保留 DB 目录供详情页与统计使用。
fn build_docx_chapters(book_id: &str, parsed: &[DocxBlocksChapter]) -> Vec<BookChapter> {
    parsed
        .iter()
        .enumerate()
        .map(|(index, chapter)| BookChapter {
            id: Uuid::new_v4().to_string(),
            book_id: book_id.to_string(),
            parent_id: None,
            title: chapter.title.clone(),
            href: None,
            order_index: index as i64,
        })
        .collect()
}

/// 把 DOCX 内嵌图片读成内存图片，键与正文里的占位符保持一致。
///
/// 不落资料库，避免书籍删除后留下无主附件。
fn docx_memory_images(source: &Path) -> Result<HashMap<String, MemoryImage>, AppError> {
    let mut images = HashMap::new();

    for (id, image) in extract_docx_images(source)? {
        let Some(format) = docx_image_format(&image.extension) else {
            continue;
        };
        let placeholder = format!("{DOCX_IMAGE_PLACEHOLDER_PREFIX}{id}.{}", image.extension);

        images.insert(
            placeholder,
            MemoryImage {
                bytes: image.bytes,
                format,
            },
        );
    }

    Ok(images)
}

fn docx_image_format(extension: &str) -> Option<ImageFormat> {
    match extension.to_ascii_lowercase().as_str() {
        "png" => Some(ImageFormat::Png),
        "jpg" | "jpeg" => Some(ImageFormat::Jpeg),
        "gif" => Some(ImageFormat::Gif),
        "webp" => Some(ImageFormat::Webp),
        _ => None,
    }
}

fn report(reporter: &ImportReporter<'_>, processed: u64, message: &str) {
    reporter(ImportProgress {
        processed,
        total: Some(100),
        message: Some(message.to_string()),
    });
}

#[cfg(test)]
#[path = "import_tests.rs"]
mod tests;
