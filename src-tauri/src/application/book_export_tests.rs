use std::path::PathBuf;

use sqlx::sqlite::SqlitePoolOptions;
use sqlx::SqlitePool;
use uuid::Uuid;

use super::*;
use crate::application::import::BookImportService;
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
    let root = std::env::temp_dir().join(format!("ripple-book-export-{}", Uuid::new_v4()));
    StorageLayout::create(&root).expect("layout")
}

fn temp_text(contents: &str) -> PathBuf {
    let path = std::env::temp_dir().join(format!("ripple-book-export-{}.txt", Uuid::new_v4()));
    std::fs::write(&path, contents).expect("write text");
    path
}

async fn import_book(pool: &SqlitePool, layout: &StorageLayout) -> (String, PathBuf) {
    let source = temp_text("第一段\n\n第二段\n");
    let book = BookImportService::new(pool, layout)
        .import_text(&source, &|_| {})
        .await
        .expect("import book");

    (book.id, source)
}

#[tokio::test]
async fn exports_original_file_unchanged() {
    let pool = test_pool().await;
    let layout = temp_layout();
    let (book_id, source) = import_book(&pool, &layout).await;
    let target = std::env::temp_dir().join(format!("ripple-book-export-{}.txt", Uuid::new_v4()));

    let result = BookExportService::new(&pool, &layout)
        .export_original(ExportBookFileInput {
            book_id,
            path: target.to_string_lossy().into_owned(),
        })
        .await
        .expect("export");

    assert_eq!(
        result.bytes,
        std::fs::metadata(&source).expect("source").len()
    );
    assert_eq!(
        std::fs::read_to_string(&target).expect("target"),
        std::fs::read_to_string(&source).expect("source text")
    );

    let _ = std::fs::remove_file(&source);
    let _ = std::fs::remove_file(&target);
    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn rejects_extension_mismatch() {
    let pool = test_pool().await;
    let layout = temp_layout();
    let (book_id, source) = import_book(&pool, &layout).await;
    let target = std::env::temp_dir().join(format!("ripple-book-export-{}.epub", Uuid::new_v4()));

    let error = BookExportService::new(&pool, &layout)
        .export_original(ExportBookFileInput {
            book_id,
            path: target.to_string_lossy().into_owned(),
        })
        .await
        .expect_err("must reject");

    assert_eq!(error.code(), "BOOK_EXPORT_FAILED");

    let _ = std::fs::remove_file(&source);
    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn rejects_target_inside_library() {
    let pool = test_pool().await;
    let layout = temp_layout();
    let (book_id, source) = import_book(&pool, &layout).await;
    let target = layout.library_dir.join("exported.txt");

    let error = BookExportService::new(&pool, &layout)
        .export_original(ExportBookFileInput {
            book_id,
            path: target.to_string_lossy().into_owned(),
        })
        .await
        .expect_err("must reject");

    assert_eq!(error.code(), "BOOK_EXPORT_FAILED");

    let _ = std::fs::remove_file(&source);
    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn reports_missing_original_file() {
    let pool = test_pool().await;
    let layout = temp_layout();
    let (book_id, source) = import_book(&pool, &layout).await;

    let files = BookService::new(&pool)
        .list_files(&book_id)
        .await
        .expect("files");
    let stored = layout
        .resolve_in_library(&files[0].relative_path)
        .expect("stored path");
    std::fs::remove_file(&stored).expect("remove stored");

    let target = std::env::temp_dir().join(format!("ripple-book-export-{}.txt", Uuid::new_v4()));
    let error = BookExportService::new(&pool, &layout)
        .export_original(ExportBookFileInput {
            book_id,
            path: target.to_string_lossy().into_owned(),
        })
        .await
        .expect_err("must fail");

    assert_eq!(error.code(), "BOOK_FILE_NOT_FOUND");

    let _ = std::fs::remove_file(&source);
    let _ = std::fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn rejects_unknown_book() {
    let pool = test_pool().await;
    let layout = temp_layout();
    let target = std::env::temp_dir().join(format!("ripple-book-export-{}.txt", Uuid::new_v4()));

    let error = BookExportService::new(&pool, &layout)
        .export_original(ExportBookFileInput {
            book_id: "missing-book".to_string(),
            path: target.to_string_lossy().into_owned(),
        })
        .await
        .expect_err("must fail");

    assert_eq!(error.code(), "BOOK_NOT_FOUND");

    let _ = std::fs::remove_dir_all(&layout.root);
}
