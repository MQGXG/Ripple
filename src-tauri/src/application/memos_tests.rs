use super::*;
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
async fn creates_lists_renames_and_updates_with_optimistic_lock() {
    let pool = test_pool().await;
    let service = MemoService::new(&pool);

    let created = service
        .create(CreateMemoInput {
            title: Some("  灵感  ".to_string()),
            content_json: Some(content("你好 world")),
        })
        .await
        .expect("create");
    assert_eq!(created.title, "灵感");
    assert_eq!(created.content_text, "你好 world");
    assert_eq!(created.word_count, 7);
    assert_eq!(created.revision, 0);

    let list = service
        .list(ListMemosInput {
            status: None,
            query: None,
            limit: Some(10),
            offset: None,
        })
        .await
        .expect("list");
    assert_eq!(list.items.len(), 1);
    assert_eq!(list.total, 1);
    assert_eq!(list.items[0].preview, "你好 world");

    let by_title = service
        .list(ListMemosInput {
            status: None,
            query: Some("灵感".to_string()),
            limit: Some(10),
            offset: None,
        })
        .await
        .expect("search title");
    assert_eq!(by_title.items.len(), 1);
    assert_eq!(by_title.total, 1);

    let by_content = service
        .list(ListMemosInput {
            status: None,
            query: Some("world".to_string()),
            limit: Some(10),
            offset: None,
        })
        .await
        .expect("search content");
    assert_eq!(by_content.items.len(), 1);
    assert_eq!(by_content.total, 1);

    let updated = service
        .update(UpdateMemoInput {
            id: created.id.clone(),
            base_revision: 0,
            content_json: content("新的内容"),
        })
        .await
        .expect("update");
    assert_eq!(updated.revision, 1);
    assert_eq!(updated.content_text, "新的内容");
    assert_eq!(updated.word_count, 4);

    let error = service
        .update(UpdateMemoInput {
            id: created.id.clone(),
            base_revision: 0,
            content_json: content("旧 revision"),
        })
        .await
        .expect_err("conflict");
    assert_eq!(error.code(), "MEMO_REVISION_CONFLICT");
    match error {
        AppError::Business {
            details: Some(details),
            ..
        } => assert_eq!(details["currentRevision"], 1),
        _ => panic!("conflict should carry details"),
    }

    let renamed = service
        .rename(RenameMemoInput {
            id: created.id.clone(),
            title: "  新标题  ".to_string(),
        })
        .await
        .expect("rename");
    assert_eq!(renamed.title, "新标题");
    assert_eq!(renamed.revision, 1);

    let fetched = service.get(&created.id).await.expect("get");
    assert_eq!(fetched.title, "新标题");
    assert_eq!(fetched.content_text, "新的内容");
}

#[tokio::test]
async fn soft_delete_restore_and_purge() {
    let pool = test_pool().await;
    let service = MemoService::new(&pool);
    let created = service
        .create(CreateMemoInput {
            title: Some("待回收".to_string()),
            content_json: None,
        })
        .await
        .expect("create");

    service.delete(&created.id).await.expect("delete");
    assert_eq!(
        service.get(&created.id).await.expect_err("hidden").code(),
        "MEMO_NOT_FOUND"
    );

    let deleted = service
        .list(ListMemosInput {
            status: Some("deleted".to_string()),
            query: None,
            limit: Some(10),
            offset: None,
        })
        .await
        .expect("deleted list");
    assert_eq!(deleted.items.len(), 1);
    assert_eq!(deleted.total, 1);

    let active = service
        .list(ListMemosInput {
            status: Some("active".to_string()),
            query: None,
            limit: Some(10),
            offset: None,
        })
        .await
        .expect("active list");
    assert!(active.items.is_empty());
    assert_eq!(active.total, 0);

    let restored = service.restore(&created.id).await.expect("restore");
    assert!(restored.deleted_at.is_none());

    let error = service
        .purge(&created.id)
        .await
        .expect_err("must delete first");
    assert_eq!(error.code(), "MEMO_INVALID_INPUT");

    service.delete(&created.id).await.expect("delete again");
    service.purge(&created.id).await.expect("purge");

    let empty = service
        .list(ListMemosInput {
            status: Some("deleted".to_string()),
            query: None,
            limit: Some(10),
            offset: None,
        })
        .await
        .expect("deleted list");
    assert!(empty.items.is_empty());
    assert_eq!(empty.total, 0);
}

#[tokio::test]
async fn paginates_with_total_count() {
    let pool = test_pool().await;
    let service = MemoService::new(&pool);

    for index in 0..3 {
        service
            .create(CreateMemoInput {
                title: Some(format!("条目 {index}")),
                content_json: None,
            })
            .await
            .expect("create");
    }

    let first = service
        .list(ListMemosInput {
            status: None,
            query: None,
            limit: Some(2),
            offset: Some(0),
        })
        .await
        .expect("first page");
    assert_eq!(first.items.len(), 2);
    assert_eq!(first.total, 3);

    let second = service
        .list(ListMemosInput {
            status: None,
            query: None,
            limit: Some(2),
            offset: Some(2),
        })
        .await
        .expect("second page");
    assert_eq!(second.items.len(), 1);
    assert_eq!(second.total, 3);

    let first_ids: Vec<&str> = first.items.iter().map(|memo| memo.id.as_str()).collect();
    assert!(!first_ids.contains(&second.items[0].id.as_str()));

    let filtered = service
        .list(ListMemosInput {
            status: None,
            query: Some("条目 1".to_string()),
            limit: Some(2),
            offset: Some(0),
        })
        .await
        .expect("filtered page");
    assert_eq!(filtered.total, 1);
}

#[tokio::test]
async fn creates_empty_memo_with_default_title() {
    let pool = test_pool().await;
    let memo = MemoService::new(&pool)
        .create(CreateMemoInput {
            title: None,
            content_json: None,
        })
        .await
        .expect("create");

    assert_eq!(memo.title, DEFAULT_TITLE);
    assert_eq!(memo.content_text, "");
    assert_eq!(memo.word_count, 0);
    assert_eq!(memo.revision, 0);
}

#[tokio::test]
async fn rejects_invalid_input() {
    let pool = test_pool().await;
    let service = MemoService::new(&pool);

    let long_title = "很".repeat(MAX_TITLE_CHARS + 1);
    assert_eq!(
        service
            .create(CreateMemoInput {
                title: Some(long_title),
                content_json: None,
            })
            .await
            .expect_err("long title")
            .code(),
        "MEMO_INVALID_INPUT"
    );

    assert_eq!(
        service
            .create(CreateMemoInput {
                title: None,
                content_json: Some(json!({ "type": "paragraph" })),
            })
            .await
            .expect_err("invalid content")
            .code(),
        "MEMO_INVALID_INPUT"
    );

    assert_eq!(
        service
            .list(ListMemosInput {
                status: Some("archived".to_string()),
                query: None,
                limit: None,
                offset: None,
            })
            .await
            .expect_err("invalid status")
            .code(),
        "MEMO_INVALID_INPUT"
    );
}
