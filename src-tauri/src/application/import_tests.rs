use super::*;
use crate::application::book_deletion::BookDeletionService;
use crate::infrastructure::database::repositories::book_chapter_repository::BookChapterRepository;
use crate::infrastructure::filesystem::storage::FileStorageService;
use std::io::{Read, Write};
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

fn read_epub_entry(path: &Path, name: &str) -> String {
    let file = std::fs::File::open(path).expect("epub file");
    let mut archive = zip::ZipArchive::new(file).expect("epub zip");
    let mut entry = archive.by_name(name).expect("epub entry");
    let mut text = String::new();
    entry.read_to_string(&mut text).expect("read entry");
    text
}

fn write_docx_with_image(path: &Path) {
    let file = std::fs::File::create(path).expect("docx file");
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    let document = r#"<?xml version="1.0" encoding="UTF-8"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
  xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"
  xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"
  xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"
  xmlns:pic="http://schemas.openxmlformats.org/drawingml/2006/picture">
  <w:body>
    <w:p><w:r><w:t>图文章</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文</w:t></w:r></w:p>
    <w:p><w:r><w:drawing><wp:inline><wp:extent cx="100" cy="100"/><wp:docPr id="1" name="图片" descr="示意图"/><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="1" name="image1.png"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="rId5"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr/></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>
    <w:sectPr/>
  </w:body>
</w:document>"#;

    let relationships = r#"<?xml version="1.0" encoding="UTF-8"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId5" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.png"/>
</Relationships>"#;

    let core = r#"<?xml version="1.0" encoding="UTF-8"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:title>图文文档</dc:title>
</cp:coreProperties>"#;

    for (name, content) in [
        ("word/document.xml", document),
        ("docProps/core.xml", core),
        ("word/_rels/document.xml.rels", relationships),
    ] {
        writer.start_file(name, options).expect("zip entry");
        writer.write_all(content.as_bytes()).expect("write entry");
    }

    writer
        .start_file("word/media/image1.png", options)
        .expect("image entry");
    writer.write_all(&png_bytes()).expect("write image");
    writer.finish().expect("finish zip");
}

fn png_bytes() -> Vec<u8> {
    let mut bytes = vec![0u8; 24];
    bytes[..8].copy_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
    bytes[12..16].copy_from_slice(b"IHDR");
    bytes[16..20].copy_from_slice(&2u32.to_be_bytes());
    bytes[20..24].copy_from_slice(&1u32.to_be_bytes());
    bytes
}

fn write_docx(path: &Path) {
    let file = std::fs::File::create(path).expect("docx file");
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    let entries = [
        (
            "word/document.xml",
            r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p><w:r><w:t>第1章 开始</w:t></w:r></w:p>
    <w:p><w:r><w:rPr><w:b/></w:rPr><w:t>正文一</w:t></w:r></w:p>
    <w:p><w:r><w:t>第2章 继续</w:t></w:r></w:p>
    <w:p><w:r><w:t>正文二</w:t></w:r></w:p>
    <w:sectPr/>
  </w:body>
</w:document>"#,
        ),
        (
            "docProps/core.xml",
            r#"<?xml version="1.0" encoding="UTF-8"?>
<cp:coreProperties xmlns:cp="http://schemas.openxmlformats.org/package/2006/metadata/core-properties" xmlns:dc="http://purl.org/dc/elements/1.1/">
  <dc:title>测试文档</dc:title>
  <dc:creator>王五</dc:creator>
</cp:coreProperties>"#,
        ),
    ];

    for (name, content) in entries {
        writer.start_file(name, options).expect("zip entry");
        writer.write_all(content.as_bytes()).expect("write entry");
    }

    writer.finish().expect("finish zip");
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

    let stored =
        std::fs::read(layout.books_dir.join(&book.id).join("龙族(江南).txt")).expect("stored text");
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
async fn imports_docx_as_epub() {
    let layout = temp_layout();
    let pool = test_pool().await;
    let source = layout.root.join("稿件.docx");
    write_docx(&source);

    let service = BookImportService::new(&pool, &layout);
    let book = service.import(&source, &|_| {}).await.expect("import docx");

    assert_eq!(book.title, "测试文档");
    assert_eq!(book.source_format, "docx");
    assert_eq!(book.authors_json, "[\"王五\"]");

    let files = BookFileRepository::new(&pool)
        .list_by_book(&book.id)
        .await
        .expect("files");
    assert_eq!(files[0].file_format, "epub");
    assert_eq!(files[0].mime_type.as_deref(), Some(MIME_EPUB));
    assert!(layout.books_dir.join(&book.id).join("稿件.epub").exists());

    let stored = layout.books_dir.join(&book.id).join("稿件.epub");
    let parsed = parse_epub(&stored).expect("epub parses back");
    assert_eq!(parsed.title, "测试文档");
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "第1章 开始");
    assert_eq!(parsed.chapters[1].title, "第2章 继续");
    assert!(
        read_epub_entry(&stored, "OEBPS/chapter-0001.xhtml").contains("<strong>正文一</strong>")
    );

    let chapters = BookChapterRepository::new(&pool)
        .list_by_book(&book.id)
        .await
        .expect("chapters");
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].title, "第1章 开始");
    assert!(chapters[0].href.is_none());
    assert_eq!(chapters[1].title, "第2章 继续");

    // 去重使用源 DOCX 哈希：生成的 EPUB 带时间戳，不能作为去重键。
    let error = service
        .import(&source, &|_| {})
        .await
        .expect_err("duplicate docx");
    assert_eq!(error.code(), "BOOK_ALREADY_IMPORTED");

    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn imports_real_word_sample_as_epub() {
    let layout = temp_layout();
    let pool = test_pool().await;
    // 复用写作侧的真实 Word 夹具，确认真实 OOXML 也能走通书库导入。
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../tests/fixtures/docx/word-sample.docx");

    let service = BookImportService::new(&pool, &layout);
    let book = service
        .import(&source, &|_| {})
        .await
        .expect("import real docx");

    assert_eq!(book.title, "真实 Word 样本");
    assert_eq!(book.source_format, "docx");

    let files = BookFileRepository::new(&pool)
        .list_by_book(&book.id)
        .await
        .expect("files");
    assert_eq!(files[0].file_format, "epub");

    let stored = layout.books_dir.join(&book.id).join("word-sample.epub");
    let parsed = parse_epub(&stored).expect("epub parses back");
    assert_eq!(parsed.title, "真实 Word 样本");
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "前言");
    assert_eq!(parsed.chapters[1].title, "第一章");

    let chapter = read_epub_entry(&stored, "OEBPS/chapter-0002.xhtml");
    assert!(chapter.contains("普通正文"));
    assert!(chapter.contains("<strong>"));

    let chapters = BookChapterRepository::new(&pool)
        .list_by_book(&book.id)
        .await
        .expect("chapters");
    assert_eq!(chapters.len(), 2);
    assert_eq!(chapters[0].title, "前言");
    assert_eq!(chapters[1].title, "第一章");

    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn imports_docx_images_into_epub() {
    let layout = temp_layout();
    let pool = test_pool().await;
    let source = layout.root.join("图文.docx");
    write_docx_with_image(&source);

    let service = BookImportService::new(&pool, &layout);
    let book = service
        .import(&source, &|_| {})
        .await
        .expect("import docx with image");

    let stored = layout.books_dir.join(&book.id).join("图文.epub");
    let mut archive =
        zip::ZipArchive::new(std::fs::File::open(&stored).expect("epub")).expect("zip");
    assert!(archive.by_name("OEBPS/images/image1.png").is_ok());

    let chapter = read_epub_entry(&stored, "OEBPS/chapter-0001.xhtml");
    assert!(chapter.contains("<img"));

    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn rejects_reimport_while_book_in_trash() {
    let layout = temp_layout();
    let pool = test_pool().await;
    let source = layout.root.join("回收.docx");
    write_docx(&source);

    let service = BookImportService::new(&pool, &layout);
    let book = service.import(&source, &|_| {}).await.expect("import docx");

    BookDeletionService::new(&pool, &layout)
        .delete(&book.id)
        .await
        .expect("delete");

    let error = service
        .import(&source, &|_| {})
        .await
        .expect_err("book in trash");

    assert_eq!(error.code(), "BOOK_IN_TRASH");

    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn rejects_invalid_docx() {
    let layout = temp_layout();
    let pool = test_pool().await;
    let source = layout.root.join("broken.docx");
    write_text(&source, "not a zip");

    let service = BookImportService::new(&pool, &layout);
    let error = service
        .import(&source, &|_| {})
        .await
        .expect_err("invalid docx");

    assert_eq!(error.code(), "BOOK_PARSE_FAILED");
    assert!(BookRepository::new(&pool)
        .list(10)
        .await
        .expect("list")
        .is_empty());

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
