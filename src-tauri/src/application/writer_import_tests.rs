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
async fn appends_chapters_to_existing_work() {
    let pool = test_pool().await;
    let service = WriterImportService::new(&pool);
    let created = service
        .commit(WriterImportCommitInput {
            title: "续写作品".to_string(),
            author: None,
            description: None,
            chapters: vec![WriterImportCommitChapter {
                title: "第1章".to_string(),
                content_json: content("正文一"),
            }],
        })
        .await
        .expect("commit");

    let appended = service
        .append(WriterImportAppendInput {
            work_id: created.work_id.clone(),
            chapters: vec![
                WriterImportCommitChapter {
                    title: "第2章".to_string(),
                    content_json: content("正文二"),
                },
                WriterImportCommitChapter {
                    title: "第3章".to_string(),
                    content_json: content("正文三"),
                },
            ],
        })
        .await
        .expect("append");

    assert_eq!(appended.chapters, 2);
    assert_eq!(appended.document_ids.len(), 2);

    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT title, sort_order FROM documents WHERE work_id = ? ORDER BY sort_order",
    )
    .bind(&created.work_id)
    .fetch_all(&pool)
    .await
    .expect("documents");
    assert_eq!(
        rows,
        vec![
            ("第1章".to_string(), 0),
            ("第2章".to_string(), 1),
            ("第3章".to_string(), 2)
        ]
    );

    let (version_count,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM document_versions v
             JOIN documents d ON d.id = v.document_id
             WHERE d.work_id = ?",
    )
    .bind(&created.work_id)
    .fetch_one(&pool)
    .await
    .expect("versions");
    assert_eq!(version_count, 3);
}

#[tokio::test]
async fn rolls_back_append_when_a_chapter_is_invalid() {
    let pool = test_pool().await;
    let service = WriterImportService::new(&pool);
    let created = service
        .commit(WriterImportCommitInput {
            title: "续写作品".to_string(),
            author: None,
            description: None,
            chapters: vec![WriterImportCommitChapter {
                title: "第1章".to_string(),
                content_json: content("正文一"),
            }],
        })
        .await
        .expect("commit");

    let error = service
        .append(WriterImportAppendInput {
            work_id: created.work_id.clone(),
            chapters: vec![
                WriterImportCommitChapter {
                    title: "第2章".to_string(),
                    content_json: content("正文二"),
                },
                WriterImportCommitChapter {
                    title: "第3章".to_string(),
                    content_json: json!({}),
                },
            ],
        })
        .await
        .expect_err("invalid chapter");
    assert_eq!(error.code(), "WRITER_IMPORT_FAILED");

    let (count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM documents WHERE work_id = ? AND deleted_at IS NULL")
            .bind(&created.work_id)
            .fetch_one(&pool)
            .await
            .expect("documents");
    assert_eq!(count, 1);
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
