use super::*;
use crate::application::documents::{CreateDocumentInput, DocumentService};
use crate::infrastructure::database::pool::init_pool;
use serde_json::json;
use uuid::Uuid;

async fn setup() -> (StorageLayout, SqlitePool, String) {
    let root = std::env::temp_dir().join(format!("ripple-snapshot-{}", Uuid::new_v4()));
    let storage = StorageLayout::create(&root).expect("layout");
    let pool = init_pool(&storage.database_dir.join("app.sqlite"))
        .await
        .expect("pool");

    sqlx::query(
        "INSERT INTO writer_works (id, title, order_index, created_at, updated_at)
         VALUES ('work-1', '作品', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("work");

    let document = DocumentService::new(&pool)
        .create(CreateDocumentInput {
            work_id: Some("work-1".to_string()),
            title: Some("第一章".to_string()),
            folder_id: None,
            content_json: Some(json!({
                "type": "doc",
                "content": [{
                    "type": "paragraph",
                    "content": [{ "type": "text", "text": "正文" }]
                }]
            })),
        })
        .await
        .expect("document");

    (storage, pool, document.id)
}

#[tokio::test]
async fn writes_txt_and_json_and_throttles() {
    let (storage, pool, document_id) = setup().await;
    let service = DocumentSnapshotService::new(&pool, &storage);

    let first = service
        .snapshot(DocumentSnapshotInput {
            document_id: document_id.clone(),
            force: false,
            min_interval_seconds: 600,
            retention: 20,
        })
        .await
        .expect("first snapshot");
    assert!(!first.skipped);
    assert!(std::path::Path::new(first.txt_path.as_deref().unwrap()).is_file());
    assert!(std::path::Path::new(first.json_path.as_deref().unwrap()).is_file());

    let second = service
        .snapshot(DocumentSnapshotInput {
            document_id: document_id.clone(),
            force: false,
            min_interval_seconds: 600,
            retention: 20,
        })
        .await
        .expect("second snapshot");
    assert!(second.skipped);

    let forced = service
        .snapshot(DocumentSnapshotInput {
            document_id,
            force: true,
            min_interval_seconds: 600,
            retention: 20,
        })
        .await
        .expect("forced snapshot");
    assert!(!forced.skipped);

    pool.close().await;
    let _ = std::fs::remove_dir_all(&storage.root);
}

#[tokio::test]
async fn prunes_old_snapshot_pairs() {
    let (storage, pool, document_id) = setup().await;
    let service = DocumentSnapshotService::new(&pool, &storage);
    let directory = storage
        .backups_dir
        .join("chapters")
        .join("work-1")
        .join(&document_id);

    for _ in 0..3 {
        service
            .snapshot(DocumentSnapshotInput {
                document_id: document_id.clone(),
                force: true,
                min_interval_seconds: 0,
                retention: 1,
            })
            .await
            .expect("snapshot");
    }

    let json_count = std::fs::read_dir(&directory)
        .expect("read")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".json"))
        .count();
    let txt_count = std::fs::read_dir(&directory)
        .expect("read")
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_string_lossy().ends_with(".txt"))
        .count();

    assert_eq!(json_count, 1);
    assert_eq!(txt_count, 1);

    pool.close().await;
    let _ = std::fs::remove_dir_all(&storage.root);
}
