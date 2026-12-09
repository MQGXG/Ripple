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

    pool
}

async fn seed(pool: &SqlitePool) {
    sqlx::query(
        "INSERT INTO books (id, title, authors_json, description, source_format, created_at, updated_at)
         VALUES ('book-1', '江湖旧事', '[\"作者\"]', '一本测试书', 'txt', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(pool)
    .await
    .expect("book");

    sqlx::query(
        "INSERT INTO book_chapters (id, book_id, title, order_index)
         VALUES ('chapter-1', 'book-1', '第一章 江湖', 0)",
    )
    .execute(pool)
    .await
    .expect("chapter");

    sqlx::query(
        "INSERT INTO writer_works (id, title, order_index, created_at, updated_at)
         VALUES ('work-1', '写作作品', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(pool)
    .await
    .expect("work");

    sqlx::query(
        "INSERT INTO documents
         (id, work_id, title, content_json, content_text, word_count, revision, sort_order, created_at, updated_at)
         VALUES ('doc-1', 'work-1', '第一章', '{\"type\":\"doc\",\"content\":[]}', '江湖夜雨十年灯', 7, 0, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(pool)
    .await
    .expect("document");

    sqlx::query(
        "INSERT INTO excerpts (id, content, note, created_at, updated_at)
         VALUES ('excerpt-1', '江湖路远', '摘录备注', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(pool)
    .await
    .expect("excerpt");

    sqlx::query(
        "INSERT INTO notes (id, title, content_json, content_text, created_at, updated_at)
         VALUES ('note-1', '江湖笔记', '{\"type\":\"doc\",\"content\":[]}', '归途远', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(pool)
    .await
    .expect("note");

    sqlx::query(
        "INSERT INTO memos
         (id, title, content_json, content_text, word_count, revision, created_at, updated_at)
         VALUES ('memo-1', '灵感笔记', '{\"type\":\"doc\",\"content\":[]}', '江湖夜雨边的灵感', 8, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(pool)
    .await
    .expect("memo");

    sqlx::query(
        "INSERT INTO writer_characters
         (id, work_id, name, aliases_json, aliases_text, intro_json, intro_text, sort_order, revision, created_at, updated_at)
         VALUES ('character-1', 'work-1', '江湖客', '[\"刀客\"]', '刀客', '{\"type\":\"doc\",\"content\":[]}', '行走江湖的刀客', 0, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(pool)
    .await
    .expect("character");
}

#[tokio::test]
async fn searches_chinese_by_substring_and_trigram() {
    let pool = test_pool().await;
    seed(&pool).await;
    let service = SearchService::new(&pool);

    let two_chars = service
        .search(SearchInput {
            work_id: None,
            query: "江湖".to_string(),
            limit: Some(20),
        })
        .await
        .expect("search 2 chars");
    assert!(two_chars
        .iter()
        .any(|item| item.kind == "document" && item.id == "doc-1"));
    assert!(two_chars
        .iter()
        .any(|item| item.kind == "book" && item.id == "book-1"));
    assert!(two_chars
        .iter()
        .any(|item| item.kind == "chapter" && item.id == "chapter-1"));
    assert!(two_chars
        .iter()
        .any(|item| item.kind == "excerpt" && item.id == "excerpt-1"));
    assert!(two_chars
        .iter()
        .any(|item| item.kind == "note" && item.id == "note-1"));
    assert!(two_chars
        .iter()
        .any(|item| item.kind == "memo" && item.id == "memo-1"));
    assert!(two_chars
        .iter()
        .any(|item| item.kind == "character" && item.id == "character-1"));

    let three_chars = service
        .search(SearchInput {
            work_id: None,
            query: "江湖夜".to_string(),
            limit: Some(20),
        })
        .await
        .expect("search 3 chars");
    assert!(three_chars
        .iter()
        .any(|item| item.kind == "document" && item.id == "doc-1"));
    assert!(three_chars
        .iter()
        .any(|item| item.kind == "memo" && item.id == "memo-1"));
}

#[tokio::test]
async fn indexes_memos_and_filters_soft_deleted() {
    let pool = test_pool().await;
    seed(&pool).await;
    let service = SearchService::new(&pool);

    let like_results = service
        .search(SearchInput {
            work_id: None,
            query: "灵感".to_string(),
            limit: Some(20),
        })
        .await
        .expect("like search");
    assert!(like_results
        .iter()
        .any(|item| item.kind == "memo" && item.id == "memo-1"));

    sqlx::query("UPDATE memos SET content_text = '新的备忘录正文' WHERE id = 'memo-1'")
        .execute(&pool)
        .await
        .expect("update memo");

    let updated = service
        .search(SearchInput {
            work_id: None,
            query: "备忘录正".to_string(),
            limit: Some(20),
        })
        .await
        .expect("search updated memo");
    assert!(updated
        .iter()
        .any(|item| item.kind == "memo" && item.id == "memo-1"));

    sqlx::query("UPDATE memos SET deleted_at = '2026-01-02T00:00:00Z' WHERE id = 'memo-1'")
        .execute(&pool)
        .await
        .expect("soft delete memo");

    let deleted = service
        .search(SearchInput {
            work_id: None,
            query: "备忘录正".to_string(),
            limit: Some(20),
        })
        .await
        .expect("search deleted memo");
    assert!(!deleted
        .iter()
        .any(|item| item.kind == "memo" && item.id == "memo-1"));
}

#[tokio::test]
async fn indexes_characters_and_filters_soft_deleted() {
    let pool = test_pool().await;
    seed(&pool).await;
    let service = SearchService::new(&pool);

    let results = service
        .search(SearchInput {
            work_id: None,
            query: "江湖客".to_string(),
            limit: Some(20),
        })
        .await
        .expect("character search");
    assert!(results.iter().any(|item| {
        item.kind == "character"
            && item.id == "character-1"
            && item.work_id.as_deref() == Some("work-1")
            && !item.snippet.is_empty()
    }));

    sqlx::query("UPDATE writer_characters SET name = '归途客' WHERE id = 'character-1'")
        .execute(&pool)
        .await
        .expect("update character");

    let updated = service
        .search(SearchInput {
            work_id: None,
            query: "归途客".to_string(),
            limit: Some(20),
        })
        .await
        .expect("search updated character");
    assert!(updated
        .iter()
        .any(|item| item.kind == "character" && item.id == "character-1"));

    sqlx::query(
        "UPDATE writer_characters SET deleted_at = '2026-01-02T00:00:00Z' WHERE id = 'character-1'",
    )
    .execute(&pool)
    .await
    .expect("soft delete character");

    let deleted = service
        .search(SearchInput {
            work_id: None,
            query: "归途客".to_string(),
            limit: Some(20),
        })
        .await
        .expect("search deleted character");
    assert!(!deleted
        .iter()
        .any(|item| item.kind == "character" && item.id == "character-1"));
}

#[tokio::test]
async fn searches_only_the_requested_work() {
    let pool = test_pool().await;
    seed(&pool).await;
    let service = SearchService::new(&pool);

    let like_results = service
        .search(SearchInput {
            work_id: Some("work-1".to_string()),
            query: "江湖".to_string(),
            limit: Some(20),
        })
        .await
        .expect("work search 2 chars");

    assert!(like_results.iter().all(|item| item.kind == "document"));
    assert!(like_results.iter().any(|item| item.id == "doc-1"));
    assert!(!like_results
        .iter()
        .any(|item| item.kind == "book" || item.kind == "excerpt" || item.kind == "note"));
    assert!(like_results
        .iter()
        .any(|item| item.id == "doc-1" && item.match_count == Some(1)));

    let fts_results = service
        .search(SearchInput {
            work_id: Some("work-1".to_string()),
            query: "江湖夜".to_string(),
            limit: Some(20),
        })
        .await
        .expect("work search 3 chars");

    assert!(fts_results.iter().any(|item| item.id == "doc-1"));

    let other_work = service
        .search(SearchInput {
            work_id: Some("work-other".to_string()),
            query: "江湖".to_string(),
            limit: Some(20),
        })
        .await
        .expect("other work");

    assert!(other_work.is_empty());
}

#[tokio::test]
async fn reflects_updates_and_filters_soft_deleted_books() {
    let pool = test_pool().await;
    seed(&pool).await;
    let service = SearchService::new(&pool);

    sqlx::query("UPDATE documents SET content_text = '归途远' WHERE id = 'doc-1'")
        .execute(&pool)
        .await
        .expect("update document");

    let updated = service
        .search(SearchInput {
            work_id: None,
            query: "归途".to_string(),
            limit: Some(20),
        })
        .await
        .expect("search updated");
    assert!(updated
        .iter()
        .any(|item| item.kind == "document" && item.id == "doc-1"));

    sqlx::query("UPDATE books SET deleted_at = '2026-01-02T00:00:00Z' WHERE id = 'book-1'")
        .execute(&pool)
        .await
        .expect("soft delete book");

    let deleted = service
        .search(SearchInput {
            work_id: None,
            query: "江湖".to_string(),
            limit: Some(20),
        })
        .await
        .expect("search deleted");
    assert!(!deleted
        .iter()
        .any(|item| item.kind == "book" && item.id == "book-1"));
    assert!(!deleted
        .iter()
        .any(|item| item.kind == "chapter" && item.id == "chapter-1"));
}

#[tokio::test]
async fn rejects_overlong_query() {
    let pool = test_pool().await;
    let service = SearchService::new(&pool);
    let error = service
        .search(SearchInput {
            work_id: None,
            query: "长".repeat(101),
            limit: Some(20),
        })
        .await
        .expect_err("query too long");
    assert_eq!(error.code(), "SEARCH_INVALID_INPUT");
}
