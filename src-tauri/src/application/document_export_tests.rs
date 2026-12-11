use std::collections::HashMap;
use std::io::Read;

use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;

use super::*;
use crate::application::document_folders::{CreateDocumentFolderInput, DocumentFolderService};
use crate::application::documents::{CreateDocumentInput, DocumentService};
use crate::application::export_file::write_error;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::parsers::docx::parse_docx;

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
    let error = validate_export_path("D:/tmp/novel.txt", "docx").expect_err("must reject");

    assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");
}

#[test]
fn rejects_missing_parent_directory() {
    let path = std::env::temp_dir()
        .join(format!("ripple-missing-{}", uuid::Uuid::new_v4()))
        .join("novel.docx");

    let error = validate_export_path(&path.to_string_lossy(), "docx").expect_err("must reject");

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
            volume_titles: HashMap::new(),
            include_chapter_titles: true,
            heading_offset: 1,
            page_break_between: true,
            cover_page: false,
            include_toc: false,
            page_numbers: false,
            header_title: false,
            margin_twips: 1_440,
            body_size_half_points: 21,
            line_spacing: 360,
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

#[tokio::test]
async fn exports_volume_headings_and_demotes_chapters() {
    let pool = test_pool().await;
    let layout = temp_layout();
    let documents = DocumentService::new(&pool);
    let folder = DocumentFolderService::new(&pool)
        .create(CreateDocumentFolderInput {
            work_id: None,
            name: "第一卷".to_string(),
            parent_id: None,
        })
        .await
        .expect("volume");

    let first = documents
        .create(CreateDocumentInput {
            work_id: None,
            title: Some("第一章".to_string()),
            folder_id: Some(folder.id.clone()),
            content_json: Some(content("第一段")),
        })
        .await
        .expect("first chapter");
    let second = documents
        .create(CreateDocumentInput {
            work_id: None,
            title: Some("第二章".to_string()),
            folder_id: Some(folder.id.clone()),
            content_json: Some(content("第二段")),
        })
        .await
        .expect("second chapter");

    let mut volume_titles = HashMap::new();
    volume_titles.insert(folder.id.clone(), folder.name.clone());

    let target = layout.root.join("分卷作品.docx");
    DocumentExportService::new(&pool, &layout)
        .export_docx(ExportDocxInput {
            path: target.to_string_lossy().into_owned(),
            document_ids: vec![first.id, second.id],
            title: None,
            author: None,
            subtitle: None,
            volume_titles,
            include_chapter_titles: true,
            heading_offset: 1,
            page_break_between: true,
            cover_page: false,
            include_toc: false,
            page_numbers: false,
            header_title: false,
            margin_twips: 1_440,
            body_size_half_points: 21,
            line_spacing: 360,
        })
        .await
        .expect("export");

    let bytes = std::fs::read(&target).expect("read target");
    let body = read_part(&bytes, "word/document.xml");

    // 卷标题 Heading 1 出现一次，章节标题降为 Heading 2。
    assert_eq!(body.matches(r#"<w:pStyle w:val="Heading1"/>"#).count(), 1);
    assert_eq!(body.matches(r#"<w:pStyle w:val="Heading2"/>"#).count(), 2);
    assert!(body.contains("第一卷"));
    assert!(body.find("第一卷").expect("volume") < body.find("第一章").expect("chapter"));

    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn exported_docx_can_be_parsed_back() {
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

    let target = layout.root.join("回环.docx");
    DocumentExportService::new(&pool, &layout)
        .export_docx(ExportDocxInput {
            path: target.to_string_lossy().into_owned(),
            document_ids: vec![first.id, second.id],
            title: None,
            author: None,
            subtitle: None,
            volume_titles: HashMap::new(),
            include_chapter_titles: true,
            heading_offset: 1,
            page_break_between: true,
            cover_page: false,
            include_toc: false,
            page_numbers: false,
            header_title: false,
            margin_twips: 1_440,
            body_size_half_points: 21,
            line_spacing: 360,
        })
        .await
        .expect("export");

    let parsed = parse_docx(&target).expect("parse exported docx");

    assert_eq!(parsed.chapters.len(), 2);
    assert_eq!(parsed.chapters[0].title, "第一章");
    assert_eq!(parsed.chapters[0].markdown, "第一段");
    assert_eq!(parsed.chapters[1].title, "第二章");
    assert_eq!(parsed.chapters[1].markdown, "第二段");

    let _ = std::fs::remove_dir_all(&layout.root);
}

#[test]
fn write_atomic_replaces_existing_file_without_leftovers() {
    let directory =
        std::env::temp_dir().join(format!("ripple-docx-atomic-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&directory).expect("directory");

    let target = directory.join("novel.docx");
    std::fs::write(&target, b"old").expect("old content");

    write_atomic(&target, b"new").expect("atomic write");

    assert_eq!(std::fs::read(&target).expect("read target"), b"new");

    let leftovers = std::fs::read_dir(&directory)
        .expect("read directory")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().contains(".tmp-"))
        .count();

    assert_eq!(leftovers, 0);
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn maps_permission_errors_to_actionable_messages() {
    let error = write_error(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
    let message = error.to_string();

    assert_eq!(error.code(), "DOCUMENT_EXPORT_FAILED");
    assert!(message.contains("占用") || message.contains("权限"));
}
