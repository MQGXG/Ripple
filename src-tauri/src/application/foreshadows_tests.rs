use super::*;
use crate::application::writer_works::{CreateWriterWorkInput, WriterWorkService};
use crate::domain::foreshadow::ForeshadowStatus;
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;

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

async fn create_work(pool: &SqlitePool) -> String {
    WriterWorkService::new(pool)
        .create(CreateWriterWorkInput {
            title: "测试作品".to_string(),
            author: None,
            description: None,
        })
        .await
        .expect("work")
        .work
        .id
}

async fn create_document(pool: &SqlitePool, work_id: &str, title: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO documents
         (id, work_id, folder_id, title, content_json, content_text, word_count, revision,
          sort_order, created_at, updated_at, deleted_at)
         VALUES (?, ?, NULL, ?, '{\"type\":\"doc\",\"content\":[]}', '', 0, 0, 0, ?, ?, NULL)",
    )
    .bind(&id)
    .bind(work_id)
    .bind(title)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .expect("document");

    id
}

fn locator(document_id: &str, text: &str) -> Value {
    json!({
        "documentId": document_id,
        "documentTitle": "第一章",
        "from": 3,
        "to": 3 + text.chars().count() as i64,
        "text": text,
    })
}

#[tokio::test]
async fn creates_filters_updates_and_trashes_foreshadows() {
    let pool = test_pool().await;
    let work_id = create_work(&pool).await;
    let document_id = create_document(&pool, &work_id, "第一章").await;
    let service = ForeshadowService::new(&pool);

    let created = service
        .create(CreateForeshadowInput {
            work_id: work_id.clone(),
            title: "  旧钥匙  ".to_string(),
            description: "第三章出现过的铜钥匙".to_string(),
            status: "planted".to_string(),
            planted_locator: Some(locator(&document_id, "一把旧钥匙")),
            recovered_locator: None,
        })
        .await
        .expect("create");

    assert_eq!(created.title, "旧钥匙");
    assert_eq!(created.status, ForeshadowStatus::Planted);
    let planted = created.planted_locator_json.expect("planted locator");
    assert!(planted.contains(&document_id));
    assert!(planted.contains("一把旧钥匙"));

    assert_eq!(service.list(&work_id, None).await.expect("all").len(), 1);
    assert_eq!(
        service
            .list(&work_id, Some("planted"))
            .await
            .expect("planted")
            .len(),
        1
    );
    assert!(service
        .list(&work_id, Some("recovered"))
        .await
        .expect("recovered")
        .is_empty());
    assert_eq!(
        service
            .list(&work_id, Some("bogus"))
            .await
            .expect_err("bad status")
            .code(),
        "FORESHADOW_INVALID_INPUT"
    );

    let updated = service
        .update(UpdateForeshadowInput {
            id: created.id.clone(),
            base_revision: created.revision,
            title: "铜钥匙".to_string(),
            description: "已经回收".to_string(),
            status: "recovered".to_string(),
            planted_locator: Some(locator(&document_id, "一把旧钥匙")),
            recovered_locator: Some(locator(&document_id, "铜钥匙回到手中")),
        })
        .await
        .expect("update");

    assert_eq!(updated.title, "铜钥匙");
    assert_eq!(updated.status, ForeshadowStatus::Recovered);
    assert!(updated.recovered_locator_json.is_some());
    assert_eq!(updated.revision, created.revision + 1);

    let conflict = service
        .update(UpdateForeshadowInput {
            id: created.id.clone(),
            base_revision: created.revision,
            title: "旧版本".to_string(),
            description: String::new(),
            status: "unplanted".to_string(),
            planted_locator: None,
            recovered_locator: None,
        })
        .await
        .expect_err("stale revision");
    assert_eq!(conflict.code(), "FORESHADOW_REVISION_CONFLICT");

    service.delete(&created.id).await.expect("delete");
    assert!(service
        .list(&work_id, None)
        .await
        .expect("active")
        .is_empty());
    assert_eq!(
        service.list_deleted(&work_id).await.expect("trash").len(),
        1
    );

    let restored = service.restore(&created.id).await.expect("restore");
    assert!(restored.deleted_at.is_none());
    assert_eq!(service.list(&work_id, None).await.expect("active").len(), 1);

    service.delete(&created.id).await.expect("delete again");
    service.purge(&created.id).await.expect("purge");
    assert!(service
        .list_deleted(&work_id)
        .await
        .expect("trash empty")
        .is_empty());
    assert_eq!(
        service
            .restore(&created.id)
            .await
            .expect_err("gone")
            .code(),
        "FORESHADOW_NOT_FOUND"
    );
}

#[tokio::test]
async fn validates_title_and_locator_ownership() {
    let pool = test_pool().await;
    let work_id = create_work(&pool).await;
    let other_work_id = create_work(&pool).await;
    let other_document = create_document(&pool, &other_work_id, "别处章节").await;
    let service = ForeshadowService::new(&pool);

    let blank = service
        .create(CreateForeshadowInput {
            work_id: work_id.clone(),
            title: "   ".to_string(),
            description: String::new(),
            status: String::new(),
            planted_locator: None,
            recovered_locator: None,
        })
        .await
        .expect_err("blank title");
    assert_eq!(blank.code(), "FORESHADOW_INVALID_INPUT");

    let wrong_work = service
        .create(CreateForeshadowInput {
            work_id: work_id.clone(),
            title: "越界伏笔".to_string(),
            description: String::new(),
            status: "unplanted".to_string(),
            planted_locator: Some(locator(&other_document, "别处章节")),
            recovered_locator: None,
        })
        .await
        .expect_err("wrong work");
    assert_eq!(wrong_work.code(), "FORESHADOW_INVALID_INPUT");

    let missing_text = service
        .create(CreateForeshadowInput {
            work_id: work_id.clone(),
            title: "空位置".to_string(),
            description: String::new(),
            status: "unplanted".to_string(),
            planted_locator: Some(json!({ "documentId": other_document })),
            recovered_locator: None,
        })
        .await
        .expect_err("missing text");
    assert_eq!(missing_text.code(), "FORESHADOW_INVALID_INPUT");

    let created = service
        .create(CreateForeshadowInput {
            work_id: work_id.clone(),
            title: "未记录位置".to_string(),
            description: String::new(),
            status: String::new(),
            planted_locator: None,
            recovered_locator: None,
        })
        .await
        .expect("default status");
    assert_eq!(created.status, ForeshadowStatus::Unplanted);
    assert!(created.planted_locator_json.is_none());
}
