use std::collections::HashMap;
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
    let root = std::env::temp_dir().join(format!("ripple-epub-export-{}", uuid::Uuid::new_v4()));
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

#[tokio::test]
async fn exports_documents_as_epub() {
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

    let target = std::env::temp_dir().join(format!("ripple-epub-{}.epub", uuid::Uuid::new_v4()));
    let result = EpubExportService::new(&pool, &layout)
        .export(ExportEpubInput {
            path: target.to_string_lossy().into_owned(),
            document_ids: vec![first.id.clone(), second.id.clone()],
            title: Some("测试作品".to_string()),
            author: Some("作者".to_string()),
            volume_titles: HashMap::new(),
        })
        .await
        .expect("export");

    assert_eq!(result.chapters, 2);
    assert!(result.warnings.is_empty());
    assert!(result.bytes > 0);

    let bytes = std::fs::read(&target).expect("read epub");
    let opf = read_part(&bytes, "OEBPS/content.opf");
    let nav = read_part(&bytes, "OEBPS/nav.xhtml");
    let chapter = read_part(&bytes, "OEBPS/chapter-0001.xhtml");

    assert!(opf.contains("测试作品"));
    assert!(nav.contains("第一章"));
    assert!(nav.contains("第二章"));
    assert!(chapter.contains("第一段"));

    // 用项目自己的 EPUB 解析器回读，确认生成的包结构可被识别。
    let parsed = crate::infrastructure::parsers::epub::parse_epub(&target).expect("parse epub");
    assert_eq!(parsed.title, "测试作品");
    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "第一章");

    let _ = std::fs::remove_file(&target);
    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn rejects_non_epub_extension() {
    let pool = test_pool().await;
    let layout = temp_layout();

    let error = EpubExportService::new(&pool, &layout)
        .export(ExportEpubInput {
            path: "D:/tmp/novel.docx".to_string(),
            document_ids: vec!["doc".to_string()],
            title: None,
            author: None,
            volume_titles: HashMap::new(),
        })
        .await
        .expect_err("must reject");

    assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");

    let _ = std::fs::remove_dir_all(&layout.root);
}
