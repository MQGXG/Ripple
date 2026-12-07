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
