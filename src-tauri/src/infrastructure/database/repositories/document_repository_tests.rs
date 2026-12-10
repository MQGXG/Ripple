use super::*;
use crate::domain::document::{DocumentFolder, EMPTY_DOCUMENT_JSON};
use crate::infrastructure::database::repositories::document_folder_repository::DocumentFolderRepository;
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

fn document(id: &str, folder_id: Option<&str>, title: &str) -> Document {
    Document {
        id: id.to_string(),
        work_id: None,
        folder_id: folder_id.map(str::to_string),
        title: title.to_string(),
        content_json: EMPTY_DOCUMENT_JSON.to_string(),
        content_text: String::new(),
        word_count: 0,
        revision: 0,
        sort_order: 0,
        created_at: "2026-01-01T00:00:00Z".to_string(),
        updated_at: "2026-01-01T00:00:00Z".to_string(),
        deleted_at: None,
    }
}

async fn seed_folder(pool: &SqlitePool, id: &str) {
    DocumentFolderRepository::new(pool)
        .create(&DocumentFolder {
            id: id.to_string(),
            work_id: None,
            parent_id: None,
            name: id.to_string(),
            sort_order: 0,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        })
        .await
        .expect("seed folder");
}

#[tokio::test]
async fn creates_lists_and_filters_documents() {
    let pool = test_pool().await;
    seed_folder(&pool, "folder-1").await;
    let repo = DocumentRepository::new(&pool);

    repo.create(&document("doc-1", None, "未分组文章"))
        .await
        .expect("doc 1");
    repo.create(&document("doc-2", Some("folder-1"), "文件夹文章"))
        .await
        .expect("doc 2");
    repo.create(&document("doc-3", Some("folder-1"), "另一篇"))
        .await
        .expect("doc 3");

    let all = repo
        .list(
            None,
            DocumentFolderFilter::All,
            DocumentStatus::Active,
            None,
            None,
            10,
        )
        .await
        .expect("all");
    assert_eq!(all.len(), 3);

    let ungrouped = repo
        .list(
            None,
            DocumentFolderFilter::Ungrouped,
            DocumentStatus::Active,
            None,
            None,
            10,
        )
        .await
        .expect("ungrouped");
    assert_eq!(ungrouped.len(), 1);
    assert_eq!(ungrouped[0].id, "doc-1");

    let folder = repo
        .list(
            None,
            DocumentFolderFilter::Folder("folder-1"),
            DocumentStatus::Active,
            None,
            None,
            10,
        )
        .await
        .expect("folder");
    assert_eq!(folder.len(), 2);

    let query = repo
        .list(
            None,
            DocumentFolderFilter::All,
            DocumentStatus::Active,
            None,
            Some("另一"),
            10,
        )
        .await
        .expect("query");
    assert_eq!(query.len(), 1);
    assert_eq!(query[0].id, "doc-3");
}

#[tokio::test]
async fn updates_content_with_revision_guard() {
    let pool = test_pool().await;
    let repo = DocumentRepository::new(&pool);
    repo.create(&document("doc-1", None, "标题"))
        .await
        .expect("doc");

    assert!(repo
            .update_content(
                "doc-1",
                0,
                r#"{"type":"doc","content":[{"type":"paragraph","content":[{"type":"text","text":"正文"}]}]}"#,
                "正文",
                2,
                "2026-02-01T00:00:00Z",
            )
            .await
            .expect("update"));
    let updated = repo.get("doc-1").await.expect("get").expect("doc");
    assert_eq!(updated.revision, 1);
    assert_eq!(updated.content_text, "正文");
    assert_eq!(updated.word_count, 2);

    assert!(!repo
        .update_content(
            "doc-1",
            0,
            EMPTY_DOCUMENT_JSON,
            "",
            0,
            "2026-02-02T00:00:00Z",
        )
        .await
        .expect("stale update"));
    let unchanged = repo.get("doc-1").await.expect("get").expect("doc");
    assert_eq!(unchanged.revision, 1);
    assert_eq!(unchanged.content_text, "正文");
}

#[tokio::test]
async fn renames_moves_soft_deletes_restores_and_hard_deletes() {
    let pool = test_pool().await;
    seed_folder(&pool, "folder-1").await;
    let repo = DocumentRepository::new(&pool);
    repo.create(&document("doc-1", None, "标题"))
        .await
        .expect("doc");

    assert!(repo
        .rename("doc-1", "新标题", "2026-02-01T00:00:00Z")
        .await
        .expect("rename"));
    assert!(repo
        .move_to_folder("doc-1", Some("folder-1"), "2026-02-02T00:00:00Z")
        .await
        .expect("move"));

    let moved = repo.get("doc-1").await.expect("get").expect("doc");
    assert_eq!(moved.title, "新标题");
    assert_eq!(moved.folder_id.as_deref(), Some("folder-1"));

    assert!(repo
        .soft_delete("doc-1", "2026-03-01T00:00:00Z")
        .await
        .expect("delete"));
    assert!(repo.get("doc-1").await.expect("get").is_none());
    assert!(repo.get_any("doc-1").await.expect("any").is_some());

    let deleted = repo
        .list(
            None,
            DocumentFolderFilter::All,
            DocumentStatus::Deleted,
            None,
            None,
            10,
        )
        .await
        .expect("deleted list");
    assert_eq!(deleted.len(), 1);

    assert!(repo
        .restore("doc-1", "2026-03-02T00:00:00Z")
        .await
        .expect("restore"));
    assert!(repo.get("doc-1").await.expect("get").is_some());

    assert!(repo
        .soft_delete("doc-1", "2026-03-03T00:00:00Z")
        .await
        .expect("delete again"));
    assert!(repo.hard_delete("doc-1").await.expect("purge"));
    assert!(repo.get_any("doc-1").await.expect("any").is_none());
}
