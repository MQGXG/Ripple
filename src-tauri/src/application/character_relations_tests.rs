use super::*;
use crate::application::characters::{CharacterService, CreateCharacterInput};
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

async fn create_character(pool: &SqlitePool, work_id: &str, name: &str) -> String {
    CharacterService::new(pool)
        .create(CreateCharacterInput {
            work_id: work_id.to_string(),
            group_id: None,
            name: name.to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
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
async fn creates_lists_updates_and_deletes_relations() {
    let pool = test_pool().await;
    let work_id = create_work(&pool, "关系测试").await;
    let first = create_character(&pool, &work_id, "甲").await;
    let second = create_character(&pool, &work_id, "乙").await;
    let service = CharacterRelationService::new(&pool);

    let relation = service
        .create(CreateCharacterRelationInput {
            work_id: work_id.clone(),
            from_character_id: first.clone(),
            to_character_id: second.clone(),
            from_label: "师傅".to_string(),
            to_label: "徒弟".to_string(),
            description: "亦师亦友".to_string(),
        })
        .await
        .expect("create");

    // 存储时按角色 ID 规范排序，称谓必须跟随角色一起交换，不能错位。
    let expected = if relation.from_name == "甲" {
        ("师傅", "徒弟")
    } else {
        ("徒弟", "师傅")
    };
    assert_eq!(
        (relation.from_label.as_str(), relation.to_label.as_str()),
        expected
    );
    assert!(relation.from_name == "甲" || relation.from_name == "乙");

    let reversed = service
        .create(CreateCharacterRelationInput {
            work_id: work_id.clone(),
            from_character_id: second.clone(),
            to_character_id: first.clone(),
            from_label: "徒弟".to_string(),
            to_label: "师傅".to_string(),
            description: String::new(),
        })
        .await
        .expect_err("duplicate pair");
    assert_eq!(reversed.code(), "CHARACTER_RELATION_EXISTS");

    let list = service.list(&work_id).await.expect("list");
    assert_eq!(list.len(), 1);
    assert!(!list[0].from_name.is_empty());

    let updated = service
        .update(UpdateCharacterRelationInput {
            id: relation.id.clone(),
            from_label: "对手".to_string(),
            to_label: String::new(),
            description: "分道扬镳".to_string(),
        })
        .await
        .expect("update");
    assert_eq!(updated.from_label, "对手");
    assert_eq!(updated.to_label, "");
    assert_eq!(updated.description, "分道扬镳");

    service.delete(&relation.id).await.expect("delete");
    assert!(service.list(&work_id).await.expect("list").is_empty());

    let missing = service
        .update(UpdateCharacterRelationInput {
            id: relation.id,
            from_label: "再改".to_string(),
            to_label: String::new(),
            description: String::new(),
        })
        .await
        .expect_err("missing relation");
    assert_eq!(missing.code(), "CHARACTER_RELATION_NOT_FOUND");
}

#[tokio::test]
async fn rejects_self_cross_work_and_blank_labels() {
    let pool = test_pool().await;
    let work_id = create_work(&pool, "校验测试").await;
    let character = create_character(&pool, &work_id, "甲").await;
    let service = CharacterRelationService::new(&pool);

    let self_relation = service
        .create(CreateCharacterRelationInput {
            work_id: work_id.clone(),
            from_character_id: character.clone(),
            to_character_id: character.clone(),
            from_label: "自己".to_string(),
            to_label: String::new(),
            description: String::new(),
        })
        .await
        .expect_err("self relation");
    assert_eq!(self_relation.code(), "CHARACTER_INVALID_INPUT");

    let other_work = create_work(&pool, "别的作品").await;
    let other_character = create_character(&pool, &other_work, "乙").await;
    let cross_work = service
        .create(CreateCharacterRelationInput {
            work_id: work_id.clone(),
            from_character_id: character,
            to_character_id: other_character,
            from_label: "越界".to_string(),
            to_label: String::new(),
            description: String::new(),
        })
        .await
        .expect_err("cross work");
    assert_eq!(cross_work.code(), "CHARACTER_INVALID_INPUT");

    let blank = service
        .create(CreateCharacterRelationInput {
            work_id,
            from_character_id: "a".to_string(),
            to_character_id: "b".to_string(),
            from_label: "   ".to_string(),
            to_label: String::new(),
            description: String::new(),
        })
        .await
        .expect_err("blank labels");
    assert_eq!(blank.code(), "CHARACTER_INVALID_INPUT");
}
