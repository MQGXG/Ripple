use super::*;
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

    sqlx::query(
            "INSERT INTO books
             (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
             VALUES ('book-1', '观澜', '[]', 'txt', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&pool)
        .await
        .expect("seed book");

    pool
}

fn input(content: &str, note: Option<&str>) -> CreateExcerptInput {
    CreateExcerptInput {
        book_id: "book-1".to_string(),
        locator_json: r#"{"type":"text","chapter":0,"offset":1,"length":4}"#.to_string(),
        content: content.to_string(),
        note: note.map(str::to_string),
    }
}

fn list_input(book_id: Option<&str>, limit: Option<u32>) -> ListExcerptsInput {
    ListExcerptsInput {
        book_id: book_id.map(str::to_string),
        tag_id: None,
        query: None,
        limit,
    }
}

#[tokio::test]
async fn creates_lists_updates_and_deletes_excerpt() {
    let pool = test_pool().await;
    let service = ExcerptService::new(&pool);

    let excerpt = service
        .create(input("  一段摘录  ", Some(" 备注 ")))
        .await
        .expect("create");
    assert_eq!(excerpt.content, "一段摘录");
    assert_eq!(excerpt.note.as_deref(), Some("备注"));
    assert_eq!(excerpt.book_title.as_deref(), Some("观澜"));
    assert!(excerpt.tags.is_empty());

    let list = service
        .list(list_input(Some("book-1"), Some(10)))
        .await
        .expect("list");
    assert_eq!(list.len(), 1);

    let updated = service
        .update_note("book-1", &excerpt.id, Some("新备注".to_string()))
        .await
        .expect("update");
    assert_eq!(updated.note.as_deref(), Some("新备注"));

    service.delete("book-1", &excerpt.id).await.expect("delete");
    assert!(service
        .list(list_input(Some("book-1"), None))
        .await
        .expect("list")
        .is_empty());
}

#[tokio::test]
async fn sets_tags_and_filters_excerpts() {
    let pool = test_pool().await;
    let service = ExcerptService::new(&pool);

    let excerpt = service
        .create(input("需要牢记的一句", None))
        .await
        .expect("create");

    let tagged = service
        .set_tags(
            "book-1",
            &excerpt.id,
            vec![
                " 重点 ".to_string(),
                "重点".to_string(),
                "阅读".to_string(),
                "  ".to_string(),
            ],
        )
        .await
        .expect("set tags");
    assert_eq!(tagged.tags.len(), 2);
    assert_eq!(tagged.tags[0].name, "重点");
    assert_eq!(tagged.tags[1].name, "阅读");

    let tag_id = tagged.tags[0].id.clone();
    let by_tag = service
        .list(ListExcerptsInput {
            book_id: None,
            tag_id: Some(tag_id),
            query: None,
            limit: Some(10),
        })
        .await
        .expect("tag filter");
    assert_eq!(by_tag.len(), 1);
    assert_eq!(by_tag[0].id, excerpt.id);

    let by_query = service
        .list(ListExcerptsInput {
            book_id: None,
            tag_id: None,
            query: Some(" 牢记 ".to_string()),
            limit: Some(10),
        })
        .await
        .expect("query filter");
    assert_eq!(by_query.len(), 1);

    let cleared = service
        .set_tags("book-1", &excerpt.id, Vec::new())
        .await
        .expect("clear tags");
    assert!(cleared.tags.is_empty());

    service
        .set_tags("book-1", &excerpt.id, vec!["删除清理".to_string()])
        .await
        .expect("tag for delete");
    service.delete("book-1", &excerpt.id).await.expect("delete");
    let remaining: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tags")
        .fetch_one(&pool)
        .await
        .expect("count tags");
    assert_eq!(remaining.0, 0);
}

#[tokio::test]
async fn batches_tags_deletes_and_exports() {
    let pool = test_pool().await;
    let service = ExcerptService::new(&pool);
    let first = service
        .create(input("需要牢记的一句", Some("来源备注")))
        .await
        .expect("first");
    let second = service
        .create(input("第二段摘录", None))
        .await
        .expect("second");
    let items = vec![
        ExcerptRef {
            book_id: "book-1".to_string(),
            excerpt_id: first.id.clone(),
        },
        ExcerptRef {
            book_id: "book-1".to_string(),
            excerpt_id: second.id.clone(),
        },
    ];

    let tagged = service
        .add_tags_many(BatchAddTagsInput {
            items: items.clone(),
            tags: vec!["重点".to_string(), "阅读".to_string()],
        })
        .await
        .expect("batch tags");
    assert_eq!(tagged, 2);

    let listed = service
        .list(list_input(Some("book-1"), Some(10)))
        .await
        .expect("list");
    assert!(listed.iter().all(|item| item.tags.len() == 2));

    let dir = std::env::temp_dir().join(format!("ripple-export-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("export dir");
    let markdown_path = dir.join("excerpts.md");
    let markdown = service
        .export(ExportExcerptsInput {
            format: "markdown".to_string(),
            book_id: Some("book-1".to_string()),
            tag_id: None,
            query: None,
            path: markdown_path.to_string_lossy().to_string(),
        })
        .await
        .expect("markdown export");
    assert_eq!(markdown.count, 2);
    let markdown_text = std::fs::read_to_string(&markdown_path).expect("read markdown");
    assert!(markdown_text.contains("# 观澜摘录"));
    assert!(markdown_text.contains("> 需要牢记的一句"));
    assert!(markdown_text.contains("**备注**：来源备注"));
    assert!(markdown_text.contains("**标签**：重点、阅读"));

    let json_path = dir.join("excerpts.json");
    let json = service
        .export(ExportExcerptsInput {
            format: "json".to_string(),
            book_id: None,
            tag_id: None,
            query: Some("第二段".to_string()),
            path: json_path.to_string_lossy().to_string(),
        })
        .await
        .expect("json export");
    assert_eq!(json.count, 1);
    let json_value: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&json_path).expect("read json"))
            .expect("parse json");
    assert_eq!(json_value["count"], 1);
    assert_eq!(json_value["excerpts"][0]["content"], "第二段摘录");
    assert_eq!(json_value["excerpts"][0]["tags"][0], "重点");

    let deleted = service
        .delete_many(BatchExcerptInput { items })
        .await
        .expect("batch delete");
    assert_eq!(deleted, 2);
    assert!(service
        .list(list_input(Some("book-1"), Some(10)))
        .await
        .expect("list")
        .is_empty());

    std::fs::remove_dir_all(dir).expect("cleanup export dir");
}

#[tokio::test]
async fn rejects_too_many_or_too_long_tags() {
    let pool = test_pool().await;
    let service = ExcerptService::new(&pool);
    let excerpt = service.create(input("内容", None)).await.expect("create");

    let too_many: Vec<String> = (0..9).map(|index| format!("标签{index}")).collect();
    let error = service
        .set_tags("book-1", &excerpt.id, too_many)
        .await
        .expect_err("too many");
    assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");

    let error = service
        .set_tags("book-1", &excerpt.id, vec!["长".repeat(25)])
        .await
        .expect_err("too long");
    assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");
}

#[tokio::test]
async fn rejects_empty_content_and_bad_locator() {
    let pool = test_pool().await;
    let service = ExcerptService::new(&pool);

    let error = service.create(input("   ", None)).await.expect_err("empty");
    assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");

    let mut value = input("内容", None);
    value.locator_json = "not-json".to_string();
    let error = service.create(value).await.expect_err("locator");
    assert_eq!(error.code(), "EXCERPT_INVALID_INPUT");
}

#[tokio::test]
async fn rejects_missing_book_and_updates_missing_excerpt() {
    let pool = test_pool().await;
    let service = ExcerptService::new(&pool);

    let mut value = input("内容", None);
    value.book_id = "missing".to_string();
    let error = service.create(value).await.expect_err("missing book");
    assert_eq!(error.code(), "EXCERPT_BOOK_NOT_FOUND");

    let error = service
        .update_note("book-1", "missing", Some("备注".to_string()))
        .await
        .expect_err("missing excerpt");
    assert_eq!(error.code(), "EXCERPT_NOT_FOUND");
}

#[tokio::test]
async fn rolls_back_batch_delete_when_citation_cleanup_fails() {
    let pool = test_pool().await;
    let service = ExcerptService::new(&pool);
    let first = service.create(input("第一段", None)).await.expect("first");
    let second = service.create(input("第二段", None)).await.expect("second");

    sqlx::query(
        "INSERT INTO citations
             (id, source_type, source_id, target_type, target_id, locator_json, created_at)
             VALUES ('c1', 'note', 'n1', 'excerpt', ?, NULL, '2026-01-01T00:00:00Z')",
    )
    .bind(&first.id)
    .execute(&pool)
    .await
    .expect("seed citation");

    // 让清理引用的步骤失败，验证前面的软删除与新标签清理会整体回滚。
    sqlx::query(
        "CREATE TRIGGER fail_citation_delete BEFORE DELETE ON citations
             BEGIN
                 SELECT RAISE(ABORT, 'forced citation delete failure');
             END",
    )
    .execute(&pool)
    .await
    .expect("trigger");

    let error = service
        .delete_many(BatchExcerptInput {
            items: vec![
                ExcerptRef {
                    book_id: "book-1".to_string(),
                    excerpt_id: first.id.clone(),
                },
                ExcerptRef {
                    book_id: "book-1".to_string(),
                    excerpt_id: second.id.clone(),
                },
            ],
        })
        .await
        .expect_err("citation cleanup should fail");
    assert_eq!(error.code(), "SYSTEM_DATABASE_ERROR");

    let visible = service
        .list(list_input(Some("book-1"), Some(10)))
        .await
        .expect("list");
    assert_eq!(visible.len(), 2);
}
