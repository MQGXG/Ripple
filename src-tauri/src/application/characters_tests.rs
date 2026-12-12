use super::*;
use crate::application::character_inputs::MAX_ALIASES;
use crate::application::writer_works::{CreateWriterWorkInput, WriterWorkService};
use crate::domain::character::{parse_aliases_json, CharacterAlias};
use serde_json::{json, Value};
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

async fn create_document(pool: &SqlitePool, work_id: &str) -> String {
    let id = uuid::Uuid::new_v4().to_string();
    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO documents
         (id, work_id, folder_id, title, content_json, content_text, word_count, revision,
          sort_order, created_at, updated_at, deleted_at)
         VALUES (?, ?, NULL, '设定文档', '{\"type\":\"doc\",\"content\":[]}', '', 0, 0, 0, ?, ?, NULL)",
    )
    .bind(&id)
    .bind(work_id)
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await
    .expect("document");

    id
}

fn aliases(names: &[&str]) -> Vec<CharacterAliasInput> {
    names
        .iter()
        .map(|name| CharacterAliasInput {
            name: (*name).to_string(),
            recognize: true,
        })
        .collect()
}

fn intro(text: &str) -> Value {
    json!({
        "type": "doc",
        "content": [{
            "type": "paragraph",
            "content": [{ "type": "text", "text": text }]
        }]
    })
}

#[tokio::test]
async fn creates_lists_updates_and_trashes_characters() {
    let pool = test_pool().await;
    let work_id = create_work(&pool).await;
    let service = CharacterService::new(&pool);

    let group = service.create_group(&work_id, "主角").await.expect("group");

    let created = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: Some(group.id.clone()),
            name: "  林砚  ".to_string(),
            tagline: "冷静的编辑".to_string(),
            aliases: aliases(&["小砚", "小砚"]),
            intro_json: Some(intro("一位擅长推理的编辑")),
            attributes: Vec::new(),
            profile_document_id: None,
            color: "#AABBCC".to_string(),
            tags: vec!["主角".to_string()],
        })
        .await
        .expect("create");

    assert_eq!(created.name, "林砚");
    assert_eq!(created.tagline, "冷静的编辑");
    assert_eq!(created.color, "#aabbcc");
    assert_eq!(
        parse_aliases_json(&created.aliases_json).expect("aliases"),
        vec![CharacterAlias {
            name: "小砚".to_string(),
            recognize: true
        }]
    );
    assert_eq!(created.intro_text, "一位擅长推理的编辑");
    assert_eq!(created.tags.len(), 1);
    assert_eq!(created.group_id.as_deref(), Some(group.id.as_str()));

    let list = service.list(&work_id, None).await.expect("list");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].name, "林砚");
    assert_eq!(list[0].tagline, "冷静的编辑");

    let updated = service
        .update(UpdateCharacterInput {
            id: created.id.clone(),
            base_revision: created.revision,
            group_id: None,
            name: "林砚之".to_string(),
            tagline: String::new(),
            aliases: aliases(&["阿砚"]),
            intro_json: Some(intro("改过的人物简介")),
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: vec!["主角".to_string(), "侦探".to_string()],
        })
        .await
        .expect("update");

    assert_eq!(updated.name, "林砚之");
    assert_eq!(
        parse_aliases_json(&updated.aliases_json).expect("aliases"),
        vec![CharacterAlias {
            name: "阿砚".to_string(),
            recognize: true
        }]
    );
    assert_eq!(updated.revision, created.revision + 1);
    assert!(updated.group_id.is_none());
    assert_eq!(updated.tags.len(), 2);

    let conflict = service
        .update(UpdateCharacterInput {
            id: created.id.clone(),
            base_revision: created.revision,
            group_id: None,
            name: "旧版本".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect_err("stale revision");
    assert_eq!(conflict.code(), "CHARACTER_REVISION_CONFLICT");

    service.delete(&created.id).await.expect("delete");
    assert!(service
        .list(&work_id, None)
        .await
        .expect("active")
        .is_empty());
    assert_eq!(
        service
            .list(&work_id, Some("deleted".to_string()))
            .await
            .expect("trash")
            .len(),
        1
    );

    let restored = service.restore(&created.id).await.expect("restore");
    assert!(restored.deleted_at.is_none());
    assert_eq!(service.list(&work_id, None).await.expect("active").len(), 1);
}

#[tokio::test]
async fn deleting_group_moves_characters_to_ungrouped() {
    let pool = test_pool().await;
    let work_id = create_work(&pool).await;
    let service = CharacterService::new(&pool);

    let group = service.create_group(&work_id, "配角").await.expect("group");
    let character = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: Some(group.id.clone()),
            name: "周野".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect("character");

    service.delete_group(&group.id).await.expect("dissolve");
    assert!(service
        .list_groups(&work_id)
        .await
        .expect("groups")
        .is_empty());

    let detail = service.get(&character.id).await.expect("detail");
    assert!(detail.group_id.is_none());
}

#[tokio::test]
async fn validates_names_groups_and_aliases() {
    let pool = test_pool().await;
    let work_id = create_work(&pool).await;
    let service = CharacterService::new(&pool);

    let blank = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "   ".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect_err("blank name");
    assert_eq!(blank.code(), "CHARACTER_INVALID_INPUT");

    let group = service.create_group(&work_id, "同组").await.expect("group");
    let duplicate = service
        .create_group(&work_id, " 同组 ")
        .await
        .expect_err("duplicate group");
    assert_eq!(duplicate.code(), "CHARACTER_GROUP_NAME_CONFLICT");

    let other_work = create_work(&pool).await;
    let mismatch = service
        .create(CreateCharacterInput {
            work_id: other_work,
            group_id: Some(group.id.clone()),
            name: "越界角色".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect_err("group from another work");
    assert_eq!(mismatch.code(), "CHARACTER_INVALID_INPUT");

    let too_many = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "别名太多".to_string(),
            tagline: String::new(),
            aliases: (0..=MAX_ALIASES)
                .map(|index| CharacterAliasInput {
                    name: format!("别名{index}"),
                    recognize: true,
                })
                .collect(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect_err("too many aliases");
    assert_eq!(too_many.code(), "CHARACTER_INVALID_INPUT");
}

#[tokio::test]
async fn stores_profile_fields_and_validates_binding() {
    let pool = test_pool().await;
    let work_id = create_work(&pool).await;
    let document_id = create_document(&pool, &work_id).await;
    let service = CharacterService::new(&pool);

    let created = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "沈舟".to_string(),
            tagline: "沉默的船长".to_string(),
            aliases: vec![
                CharacterAliasInput {
                    name: "舟叔".to_string(),
                    recognize: true,
                },
                CharacterAliasInput {
                    name: "老沈".to_string(),
                    recognize: false,
                },
            ],
            intro_json: None,
            attributes: vec![
                CharacterAttributeInput {
                    key: "年龄".to_string(),
                    value: "38".to_string(),
                },
                CharacterAttributeInput {
                    key: "阵营".to_string(),
                    value: "中立".to_string(),
                },
            ],
            profile_document_id: Some(document_id.clone()),
            color: "#123456".to_string(),
            tags: Vec::new(),
        })
        .await
        .expect("create");

    assert_eq!(
        created.profile_document_id.as_deref(),
        Some(document_id.as_str())
    );
    assert_eq!(created.color, "#123456");
    assert_eq!(
        parse_aliases_json(&created.aliases_json).expect("aliases"),
        vec![
            CharacterAlias {
                name: "舟叔".to_string(),
                recognize: true
            },
            CharacterAlias {
                name: "老沈".to_string(),
                recognize: false
            }
        ]
    );
    assert!(created.attributes_json.contains("阵营"));

    let other_work = create_work(&pool).await;
    let other_document = create_document(&pool, &other_work).await;
    let cross_work = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "越界设定".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: Some(other_document),
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect_err("cross-work document");
    assert_eq!(cross_work.code(), "CHARACTER_INVALID_INPUT");

    let bad_color = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "错误颜色".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: "red".to_string(),
            tags: Vec::new(),
        })
        .await
        .expect_err("bad color");
    assert_eq!(bad_color.code(), "CHARACTER_INVALID_INPUT");

    let duplicate_attribute = service
        .create(CreateCharacterInput {
            work_id,
            group_id: None,
            name: "重复属性".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: vec![
                CharacterAttributeInput {
                    key: "年龄".to_string(),
                    value: "1".to_string(),
                },
                CharacterAttributeInput {
                    key: "年龄".to_string(),
                    value: "2".to_string(),
                },
            ],
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect_err("duplicate attribute");
    assert_eq!(duplicate_attribute.code(), "CHARACTER_INVALID_INPUT");
}

#[tokio::test]
async fn reorders_characters_within_group() {
    let pool = test_pool().await;
    let work_id = create_work(&pool).await;
    let service = CharacterService::new(&pool);

    let first = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "甲".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect("first");
    let second = service
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "乙".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect("second");

    service
        .reorder(ReorderCharactersInput {
            work_id: work_id.clone(),
            group_id: None,
            ordered_ids: vec![second.id.clone(), first.id.clone()],
        })
        .await
        .expect("reorder");

    let list = service.list(&work_id, None).await.expect("list");
    assert_eq!(list[0].id, second.id);
    assert_eq!(list[1].id, first.id);

    let mismatch = service
        .reorder(ReorderCharactersInput {
            work_id,
            group_id: None,
            ordered_ids: vec![first.id.clone()],
        })
        .await
        .expect_err("incomplete order");
    assert_eq!(mismatch.code(), "CHARACTER_INVALID_INPUT");
}

#[tokio::test]
async fn purges_trashed_character_and_clears_tags() {
    let pool = test_pool().await;
    let work_id = create_work(&pool).await;
    let service = CharacterService::new(&pool);

    let character = service
        .create(CreateCharacterInput {
            work_id,
            group_id: None,
            name: "待删除".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: None,
            color: String::new(),
            tags: vec!["临时".to_string()],
        })
        .await
        .expect("create");

    let active_purge = service.purge(&character.id).await.expect_err("active");
    assert_eq!(active_purge.code(), "CHARACTER_INVALID_INPUT");

    service.delete(&character.id).await.expect("delete");
    service.purge(&character.id).await.expect("purge");

    assert!(service.get(&character.id).await.is_err());
    let orphan: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM entity_tags WHERE entity_type = 'character' AND entity_id = ?",
    )
    .bind(&character.id)
    .fetch_one(&pool)
    .await
    .expect("tag count");
    assert_eq!(orphan.0, 0);
}
