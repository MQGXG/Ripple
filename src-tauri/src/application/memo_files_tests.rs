use super::*;
use crate::application::memos::{CreateMemoInput, MemoService};
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;
use std::io::{Read, Write};
use uuid::Uuid;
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

fn temp_storage() -> StorageLayout {
    let root = std::env::temp_dir().join(format!("ripple-memo-{}", Uuid::new_v4()));
    StorageLayout::create(&root).expect("storage")
}

fn temp_docx(paragraphs: &[&str]) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!("ripple-memo-{}.docx", Uuid::new_v4()));
    let file = std::fs::File::create(&path).expect("docx file");
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);

    let body = paragraphs
        .iter()
        .map(|text| format!(r#"<w:p><w:r><w:t xml:space="preserve">{text}</w:t></w:r></w:p>"#))
        .collect::<String>();
    let document = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{body}</w:body></w:document>"#
    );

    writer
        .start_file("word/document.xml", options)
        .expect("document entry");
    writer
        .write_all(document.as_bytes())
        .expect("write document");
    writer.finish().expect("finish zip");
    path
}

#[tokio::test]
async fn exports_memo_as_docx() {
    let pool = test_pool().await;
    let storage = temp_storage();
    let memo = MemoService::new(&pool)
        .create(CreateMemoInput {
            title: Some("导出备忘录".to_string()),
            content_json: Some(json!({
                "type": "doc",
                "content": [
                    { "type": "paragraph", "content": [{ "type": "text", "text": "第一段正文" }] },
                    { "type": "paragraph", "content": [{ "type": "text", "text": "第二段正文" }] }
                ]
            })),
        })
        .await
        .expect("memo");

    let target = std::env::temp_dir().join(format!("ripple-memo-{}.docx", Uuid::new_v4()));
    let result = export_memo_docx(&pool, &storage, &memo.id, target.to_str().expect("path"))
        .await
        .expect("export");

    assert!(result.bytes > 0);
    assert_eq!(result.path, target.to_string_lossy());

    let mut archive =
        zip::ZipArchive::new(std::fs::File::open(&target).expect("file")).expect("zip");
    let mut document = String::new();
    archive
        .by_name("word/document.xml")
        .expect("document.xml")
        .read_to_string(&mut document)
        .expect("read");

    assert!(document.contains("导出备忘录"));
    assert!(document.contains("第一段正文"));
    assert!(document.contains("第二段正文"));

    let _ = std::fs::remove_file(&target);
    let _ = std::fs::remove_dir_all(&storage.root);
}

#[tokio::test]
async fn imports_docx_into_single_memo() {
    let path = temp_docx(&["第一段正文", "第二段正文"]);
    let parsed = parse_memo_file(path.to_str().expect("path")).expect("parse");

    assert!(parsed.title.contains("ripple-memo-"));
    assert!(parsed.markdown.contains("第一段正文"));
    assert!(parsed.markdown.contains("第二段正文"));
    assert!(parsed.warnings.is_empty());

    let _ = std::fs::remove_file(&path);
}

#[tokio::test]
async fn exports_memo_as_epub() {
    let pool = test_pool().await;
    let storage = temp_storage();
    let memo = MemoService::new(&pool)
        .create(CreateMemoInput {
            title: Some("电子书备忘录".to_string()),
            content_json: Some(json!({
                "type": "doc",
                "content": [
                    { "type": "paragraph", "content": [{ "type": "text", "text": "电子书正文" }] }
                ]
            })),
        })
        .await
        .expect("memo");

    let target = std::env::temp_dir().join(format!("ripple-memo-{}.epub", Uuid::new_v4()));
    let result = export_memo_epub(&pool, &storage, &memo.id, target.to_str().expect("path"))
        .await
        .expect("export");

    assert!(result.bytes > 0);

    let bytes = std::fs::read(&target).expect("read epub");
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("zip");
    let mut chapter = String::new();
    archive
        .by_name("OEBPS/chapter-0001.xhtml")
        .expect("chapter")
        .read_to_string(&mut chapter)
        .expect("read chapter");

    assert!(chapter.contains("电子书备忘录"));
    assert!(chapter.contains("电子书正文"));

    let _ = std::fs::remove_file(&target);
    let _ = std::fs::remove_dir_all(&storage.root);
}

#[test]
fn strips_docx_image_placeholders() {
    let markdown = concat!(
        "前文\n\n",
        "![图一](attachments/__docx_import__/media/image1.png)\n\n",
        "后文"
    );

    let (cleaned, removed) = strip_image_placeholders(markdown);

    assert_eq!(removed, 1);
    assert!(!cleaned.contains("__docx_import__"));
    assert!(cleaned.contains("前文"));
    assert!(cleaned.contains("后文"));
}
