use super::*;
use crate::application::characters::{CharacterAliasInput, CharacterService, CreateCharacterInput};
use crate::application::writer_works::{CreateWriterWorkInput, WriterWorkService};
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

async fn create_work(pool: &SqlitePool, title: &str) -> String {
    WriterWorkService::new(pool)
        .create(CreateWriterWorkInput {
            title: title.to_string(),
            author: None,
            description: None,
        })
        .await
        .expect("work")
        .work
        .id
}

async fn create_document(pool: &SqlitePool, work_id: &str, title: &str, text: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO documents
         (id, work_id, folder_id, title, content_json, content_text, word_count, revision,
          sort_order, created_at, updated_at, deleted_at)
         VALUES (?, ?, NULL, ?, '{\"type\":\"doc\",\"content\":[]}', ?, 0, 0, 0, ?, ?, NULL)",
    )
    .bind(&id)
    .bind(work_id)
    .bind(title)
    .bind(text)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .expect("document");

    id
}

async fn create_character(
    pool: &SqlitePool,
    work_id: &str,
    name: &str,
    aliases: &[(&str, bool)],
) -> String {
    CharacterService::new(pool)
        .create(CreateCharacterInput {
            work_id: work_id.to_string(),
            group_id: None,
            name: name.to_string(),
            tagline: String::new(),
            aliases: aliases
                .iter()
                .map(|(name, recognize)| CharacterAliasInput {
                    name: (*name).to_string(),
                    recognize: *recognize,
                })
                .collect(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect("character")
        .id
}

#[tokio::test]
async fn scans_occurrences_with_recognized_aliases_only() {
    let pool = test_pool().await;
    let work_id = create_work(&pool, "出场测试").await;
    let character_id =
        create_character(&pool, &work_id, "林砚", &[("小砚", true), ("老林", false)]).await;

    let first_document = create_document(
        &pool,
        &work_id,
        "第一章",
        "林砚走进房间，小砚笑了。老林没有出现。林砚回头。",
    )
    .await;
    let second_document = create_document(&pool, &work_id, "第二章", "小砚独自离开。").await;

    let overview = CharacterAppearanceService::new(&pool)
        .scan(&work_id)
        .await
        .expect("scan");

    let entry = overview
        .iter()
        .find(|item| item.character_id == character_id)
        .expect("overview");
    assert_eq!(entry.document_count, 2);
    assert_eq!(entry.total_count, 4);

    let appearances = CharacterAppearanceService::new(&pool)
        .list_for_character(&character_id)
        .await
        .expect("appearances");
    assert_eq!(appearances.len(), 2);
    assert_eq!(appearances[0].document_id, first_document);
    assert_eq!(appearances[0].occurrence_count, 3);
    assert_eq!(appearances[0].first_offset, Some(0));
    assert_eq!(appearances[1].document_id, second_document);
    assert_eq!(appearances[1].occurrence_count, 1);
}

#[tokio::test]
async fn rescanning_replaces_stale_rows() {
    let pool = test_pool().await;
    let work_id = create_work(&pool, "覆盖测试").await;
    let character_id = create_character(&pool, &work_id, "江声", &[]).await;
    let document_id = create_document(&pool, &work_id, "第一章", "江声来了。").await;

    CharacterAppearanceService::new(&pool)
        .scan(&work_id)
        .await
        .expect("first scan");

    sqlx::query("UPDATE documents SET content_text = '没有角色' WHERE id = ?")
        .bind(&document_id)
        .execute(&pool)
        .await
        .expect("update document");

    let overview = CharacterAppearanceService::new(&pool)
        .scan(&work_id)
        .await
        .expect("second scan");

    assert!(overview
        .iter()
        .all(|item| item.character_id != character_id));
}
