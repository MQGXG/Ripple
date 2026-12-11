use std::io::Read;

use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;

use super::*;
use crate::application::documents::{CreateDocumentInput, DocumentService};
use crate::infrastructure::filesystem::layout::StorageLayout;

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

fn temp_layout() -> StorageLayout {
    let root = std::env::temp_dir().join(format!("ripple-docx-export-{}", uuid::Uuid::new_v4()));
    StorageLayout::create(&root).expect("layout")
}

fn content(text: &str) -> serde_json::Value {
    json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "content": [{ "type": "text", "text": text }]
        }]
    })
}

fn read_part(bytes: &[u8], name: &str) -> String {
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).expect("zip");
    let mut text = String::new();

    archive
        .by_name(name)
        .expect("part")
        .read_to_string(&mut text)
        .expect("read part");

    text
}

#[test]
fn rejects_non_docx_extension() {
    let error = validate_docx_path("D:/tmp/novel.txt").expect_err("must reject");

    assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");
}

#[test]
fn rejects_missing_parent_directory() {
    let path = std::env::temp_dir()
        .join(format!("ripple-missing-{}", uuid::Uuid::new_v4()))
        .join("novel.docx");

    let error = validate_docx_path(&path.to_string_lossy()).expect_err("must reject");

    assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");
}

#[tokio::test]
async fn exports_chapters_in_requested_order_with_page_breaks() {
    let pool = test_pool().await;
    let layout = temp_layout();
    let documents = DocumentService::new(&pool);

    let first = documents
        .create(CreateDocumentInput {
            work_id: None,
            title: Some("第一章".to_string()),
            folder_id: None,
            content_json: Some(content("第一段")),
        })
        .await
        .expect("first chapter");
    let second = documents
        .create(CreateDocumentInput {
            work_id: None,
            title: Some("第二章".to_string()),
            folder_id: None,
            content_json: Some(content("第二段")),
        })
        .await
        .expect("second chapter");

    let target = layout.root.join("作品.docx");
    let result = DocumentExportService::new(&pool, &layout)
        .export_docx(ExportDocxInput {
            path: target.to_string_lossy().into_owned(),
            // 故意倒序传入，验证按 documentIds 顺序导出。
            document_ids: vec![second.id.clone(), first.id.clone()],
            title: Some("作品标题".to_string()),
            author: Some("作者".to_string()),
            subtitle: None,
            include_chapter_titles: true,
            heading_offset: 1,
            page_break_between: true,
        })
        .await
        .expect("export");

    assert_eq!(result.chapters, 2);
    assert!(result.warnings.is_empty());
    assert!(target.is_file());

    let bytes = std::fs::read(&target).expect("read target");
    let body = read_part(&bytes, "word/document.xml");

    let second_index = body.find("第二章").expect("second chapter title");
    let first_index = body.find("第一章").expect("first chapter title");
    assert!(
        second_index < first_index,
        "章节顺序必须与 documentIds 一致"
    );
    assert_eq!(body.matches(r#"<w:pStyle w:val="Heading1"/>"#).count(), 2);
    assert_eq!(body.matches(r#"<w:br w:type="page"/>"#).count(), 1);

    let core = read_part(&bytes, "docProps/core.xml");
    assert!(core.contains("作品标题"));
    assert!(core.contains("作者"));

    let _ = std::fs::remove_dir_all(&layout.root);
}
