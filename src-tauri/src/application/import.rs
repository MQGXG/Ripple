use std::path::Path;

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::book::{Book, BookChapter, BookFile};
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_file_repository::BookFileRepository;
use crate::infrastructure::database::repositories::book_import_repository::BookImportRepository;
use crate::infrastructure::database::repositories::book_repository::BookRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::{FileStorageService, StagedImport};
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

    /// 按扩展名分派：EPUB 走 zip/OPF 解析，TXT / Markdown 走文本解析。
    pub async fn import(
        &self,
        source: &Path,
        reporter: &ImportReporter<'_>,
    ) -> Result<Book, AppError> {
        let extension = extension_of(source);

        match extension.as_str() {
            "epub" => self.import_epub(source, reporter).await,
            "pdf" => self.import_pdf(source, reporter).await,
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

        if let Some(book) = BookRepository::new(self.pool).get(&file.book_id).await? {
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
        "当前支持导入 EPUB、PDF、TXT 与 Markdown",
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

fn report(reporter: &ImportReporter<'_>, processed: u64, message: &str) {
    reporter(ImportProgress {
        processed,
        total: Some(100),
        message: Some(message.to_string()),
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::repositories::book_chapter_repository::BookChapterRepository;
    use crate::infrastructure::filesystem::storage::FileStorageService;
    use std::io::Write;
    use zip::write::SimpleFileOptions;
    use zip::{CompressionMethod, ZipWriter};

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-import-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    async fn test_pool() -> SqlitePool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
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

    fn write_epub(path: &Path) {
        let file = std::fs::File::create(path).expect("epub file");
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
    <dc:title>测试之书</dc:title>
    <dc:creator>张三</dc:creator>
    <dc:creator>李四</dc:creator>
    <dc:language>zh</dc:language>
    <dc:description>&lt;p&gt;一本用于测试的书。&lt;/p&gt;</dc:description>
  </metadata>
  <manifest>
    <item id="nav" href="nav.xhtml" media-type="application/xhtml+xml" properties="nav"/>
    <item id="ch1" href="ch1.xhtml" media-type="application/xhtml+xml"/>
    <item id="ch2" href="ch2.xhtml" media-type="application/xhtml+xml"/>
  </manifest>
  <spine>
    <itemref idref="ch1"/>
    <itemref idref="ch2"/>
  </spine>
</package>"#,
            ),
            (
                "OEBPS/nav.xhtml",
                r#"<?xml version="1.0"?>
<html xmlns="http://www.w3.org/1999/xhtml" xmlns:epub="http://www.idpf.org/2007/ops">
  <body>
    <nav epub:type="toc">
      <ol>
        <li><a href="ch1.xhtml">第一章</a>
          <ol>
            <li><a href="ch1.xhtml#s1">第一节</a></li>
          </ol>
        </li>
        <li><a href="ch2.xhtml">第二章</a></li>
      </ol>
    </nav>
  </body>
</html>"#,
            ),
            ("OEBPS/ch1.xhtml", "<html><body><p>一</p></body></html>"),
            ("OEBPS/ch2.xhtml", "<html><body><p>二</p></body></html>"),
        ];

        for (name, content) in entries {
            writer.start_file(name, options).expect("zip entry");
            writer.write_all(content.as_bytes()).expect("write entry");
        }

        writer.finish().expect("finish zip");
    }

    fn write_text(path: &Path, contents: &str) {
        std::fs::write(path, contents).expect("write text");
    }

    #[tokio::test]
    async fn imports_epub_with_metadata_and_nested_chapters() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let source = layout.root.join("source.epub");
        write_epub(&source);

        let service = BookImportService::new(&pool, &layout);
        let book = service.import_epub(&source, &|_| {}).await.expect("import");

        assert_eq!(book.title, "测试之书");
        assert_eq!(book.authors_json, r#"["张三","李四"]"#);
        assert_eq!(book.language.as_deref(), Some("zh"));

        let files = BookFileRepository::new(&pool)
            .list_by_book(&book.id)
            .await
            .expect("files");
        assert_eq!(files.len(), 1);
        assert!(layout.books_dir.join(&book.id).join("source.epub").exists());

        let chapters = BookChapterRepository::new(&pool)
            .list_by_book(&book.id)
            .await
            .expect("chapters");
        assert_eq!(chapters.len(), 3);
        assert_eq!(chapters[0].title, "第一章");
        assert_eq!(
            chapters[1].parent_id.as_deref(),
            Some(chapters[0].id.as_str())
        );
        assert_eq!(chapters[2].title, "第二章");

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn imports_text_with_metadata_and_chapters() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let source = layout.root.join("龙族(江南).txt");
        write_text(
            &source,
            "书名：龙族\n作者：江南\n简介：测试简介\n\n第1章 开始\n正文一\n\n第2章 继续\n正文二\n",
        );

        let service = BookImportService::new(&pool, &layout);
        let book = service.import(&source, &|_| {}).await.expect("import text");

        assert_eq!(book.title, "龙族");
        assert_eq!(book.authors_json, r#"["江南"]"#);
        assert_eq!(book.source_format, "txt");

        let files = BookFileRepository::new(&pool)
            .list_by_book(&book.id)
            .await
            .expect("files");
        assert_eq!(files[0].file_format, "txt");
        assert_eq!(files[0].mime_type.as_deref(), Some(MIME_TEXT));

        let stored = std::fs::read(layout.books_dir.join(&book.id).join("龙族(江南).txt"))
            .expect("stored text");
        assert_eq!(String::from_utf8(stored).expect("utf8"), {
            "书名：龙族\n作者：江南\n简介：测试简介\n\n第1章 开始\n正文一\n\n第2章 继续\n正文二\n"
        });

        let chapters = BookChapterRepository::new(&pool)
            .list_by_book(&book.id)
            .await
            .expect("chapters");
        assert_eq!(chapters.len(), 2);
        assert_eq!(chapters[0].title, "第1章 开始");
        assert_eq!(chapters[0].href.as_deref(), Some("line:4"));
        assert_eq!(chapters[1].title, "第2章 继续");

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn imports_pdf_and_records_file() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let source = layout.root.join("paper.pdf");
        std::fs::write(&source, b"%PDF-1.4\n% ripple test\n").expect("write pdf");

        let service = BookImportService::new(&pool, &layout);
        let book = service.import(&source, &|_| {}).await.expect("import pdf");

        assert_eq!(book.title, "paper");
        assert_eq!(book.source_format, "pdf");
        assert_eq!(book.authors_json, "[]");

        let files = BookFileRepository::new(&pool)
            .list_by_book(&book.id)
            .await
            .expect("files");
        assert_eq!(files[0].file_format, "pdf");
        assert_eq!(files[0].mime_type.as_deref(), Some(MIME_PDF));
        assert!(layout.books_dir.join(&book.id).join("paper.pdf").exists());

        let chapters = BookChapterRepository::new(&pool)
            .list_by_book(&book.id)
            .await
            .expect("chapters");
        assert!(chapters.is_empty());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn rejects_pdf_without_header() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let source = layout.root.join("broken.pdf");
        std::fs::write(&source, b"not a pdf").expect("write");

        let service = BookImportService::new(&pool, &layout);
        let error = service
            .import(&source, &|_| {})
            .await
            .expect_err("invalid pdf");

        assert_eq!(error.code(), "BOOK_PARSE_FAILED");
        assert!(BookRepository::new(&pool)
            .list(10)
            .await
            .expect("list")
            .is_empty());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn rejects_duplicate_import_by_hash() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let source = layout.root.join("source.epub");
        write_epub(&source);

        let service = BookImportService::new(&pool, &layout);
        service.import_epub(&source, &|_| {}).await.expect("first");

        let error = service
            .import_epub(&source, &|_| {})
            .await
            .expect_err("duplicate");
        assert!(matches!(
            error,
            AppError::Business {
                code: "BOOK_ALREADY_IMPORTED",
                ..
            }
        ));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn parse_failure_leaves_no_imported_file() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let source = layout.root.join("broken.epub");
        std::fs::write(&source, b"not a zip").expect("write");

        let service = BookImportService::new(&pool, &layout);
        let error = service
            .import_epub(&source, &|_| {})
            .await
            .expect_err("parse failure");

        assert_eq!(error.code(), "BOOK_PARSE_FAILED");
        assert!(BookRepository::new(&pool)
            .list(10)
            .await
            .expect("list")
            .is_empty());
        assert!(file_count(&layout.books_dir) == 0);

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    fn file_count(root: &Path) -> usize {
        std::fs::read_dir(root)
            .map(|entries| entries.flatten().count())
            .unwrap_or(0)
    }

    #[test]
    fn sanitizes_dangerous_file_names() {
        let name = sanitize_filename(Path::new("a/b:c?.epub"), "epub").expect("name");
        assert_eq!(name, "b_c_.epub");
    }

    #[test]
    fn staging_can_be_discarded() {
        let layout = temp_layout();
        let source = layout.root.join("source.epub");
        std::fs::write(&source, b"epub").expect("write");

        let storage = FileStorageService::new(layout.clone());
        let staged = storage
            .stage_import(&source, "books/tmp/source.epub")
            .expect("stage");
        assert!(staged.temp_path.exists());
        assert!(!staged.final_path.exists());

        storage.discard_import(&staged);
        assert!(!staged.temp_path.exists());

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
