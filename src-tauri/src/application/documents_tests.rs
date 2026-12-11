use super::*;
use crate::application::document_folders::{CreateDocumentFolderInput, DocumentFolderService};
use crate::domain::document::DocumentAsset;
use serde_json::json;
use sqlx::sqlite::SqlitePoolOptions;
use std::fs;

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
    let root = std::env::temp_dir().join(format!("ripple-documents-{}", Uuid::new_v4()));
    StorageLayout::create(&root).expect("layout")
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
async fn creates_lists_updates_and_auto_snapshots() {
    let pool = test_pool().await;
    let folder = DocumentFolderService::new(&pool)
        .create(CreateDocumentFolderInput {
            work_id: None,
            name: "写作".to_string(),
            parent_id: None,
        })
        .await
        .expect("folder");
    let service = DocumentService::new(&pool);

    let created = service
        .create(CreateDocumentInput {
            work_id: None,
            title: Some("  第一篇文章  ".to_string()),
            folder_id: Some(folder.id.clone()),
            content_json: Some(content("你好 world")),
        })
        .await
        .expect("create");
    assert_eq!(created.title, "第一篇文章");
    assert_eq!(created.folder_id.as_deref(), Some(folder.id.as_str()));
    assert_eq!(created.content_text, "你好 world");
    assert_eq!(created.word_count, 7);
    assert_eq!(created.revision, 0);
    assert_eq!(service.total_word_count(None).await.expect("total"), 7);

    let list = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: Some(Some(folder.id.clone())),
            status: None,
            scope: None,
            query: None,
            limit: Some(10),
        })
        .await
        .expect("list");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].preview, "你好 world");

    let searched = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: None,
            status: None,
            scope: None,
            query: Some("第一".to_string()),
            limit: Some(10),
        })
        .await
        .expect("search");
    assert_eq!(searched.len(), 1);

    let updated = service
        .update(UpdateDocumentInput {
            id: created.id.clone(),
            base_revision: 0,
            content_json: content("新的内容"),
        })
        .await
        .expect("update");
    assert_eq!(updated.revision, 1);
    assert_eq!(updated.content_text, "新的内容");
    assert_eq!(service.total_word_count(None).await.expect("total"), 4);

    let error = service
        .update(UpdateDocumentInput {
            id: created.id.clone(),
            base_revision: 0,
            content_json: content("旧 revision"),
        })
        .await
        .expect_err("conflict");
    assert_eq!(error.code(), "DOCUMENT_REVISION_CONFLICT");
    match error {
        AppError::Business {
            details: Some(details),
            ..
        } => assert_eq!(details["currentRevision"], 1),
        _ => panic!("conflict should carry details"),
    }

    let versions = DocumentVersionRepository::new(&pool)
        .list(&created.id, 10)
        .await
        .expect("versions");
    assert_eq!(versions.len(), 2);
    assert!(versions[0].is_auto);
    assert_eq!(versions[1].change_summary.as_deref(), Some("初始版本"));
}

#[tokio::test]
async fn moves_renames_deletes_restores_and_purges_document() {
    let pool = test_pool().await;
    let layout = temp_layout();
    let folder = DocumentFolderService::new(&pool)
        .create(CreateDocumentFolderInput {
            work_id: None,
            name: "文件夹".to_string(),
            parent_id: None,
        })
        .await
        .expect("folder");
    let service = DocumentService::new(&pool);

    let created = service
        .create(CreateDocumentInput {
            work_id: None,
            title: Some("待移动".to_string()),
            folder_id: None,
            content_json: Some(content("内容")),
        })
        .await
        .expect("create");

    let moved = service
        .move_to_folder(MoveDocumentInput {
            id: created.id.clone(),
            folder_id: Some(folder.id.clone()),
        })
        .await
        .expect("move");
    assert_eq!(moved.folder_id.as_deref(), Some(folder.id.as_str()));

    let renamed = service
        .rename(RenameDocumentInput {
            id: created.id.clone(),
            title: "改名".to_string(),
        })
        .await
        .expect("rename");
    assert_eq!(renamed.title, "改名");

    let relative = "attachments/a.png";
    let path = layout.resolve_in_library(relative).expect("path");
    fs::create_dir_all(path.parent().expect("parent")).expect("dir");
    fs::write(&path, b"png").expect("file");
    DocumentAssetRepository::new(&pool)
        .create(&DocumentAsset {
            id: "asset-1".to_string(),
            document_id: created.id.clone(),
            relative_path: relative.to_string(),
            mime_type: Some("image/png".to_string()),
            created_at: "2026-01-01T00:00:00Z".to_string(),
        })
        .await
        .expect("asset");

    let error = service
        .purge(&created.id, &layout)
        .await
        .expect_err("active purge");
    assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");

    service.delete(&created.id).await.expect("delete");
    let active = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: None,
            status: None,
            scope: None,
            query: None,
            limit: Some(10),
        })
        .await
        .expect("active");
    assert!(active.is_empty());
    let deleted = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: None,
            status: Some("deleted".to_string()),
            scope: None,
            query: None,
            limit: Some(10),
        })
        .await
        .expect("deleted");
    assert_eq!(deleted.len(), 1);

    service.restore(&created.id).await.expect("restore");
    service.delete(&created.id).await.expect("delete again");
    service.purge(&created.id, &layout).await.expect("purge");

    assert!(!path.exists());
    assert!(DocumentRepository::new(&pool)
        .get_any(&created.id)
        .await
        .expect("get")
        .is_none());
    assert_eq!(
        DocumentAssetRepository::new(&pool)
            .count_by_path(relative)
            .await
            .expect("count"),
        0
    );
    assert_eq!(
        DocumentVersionRepository::new(&pool)
            .list(&created.id, 10)
            .await
            .expect("versions")
            .len(),
        0
    );

    let _ = fs::remove_dir_all(&layout.root);
}

#[tokio::test]
async fn appends_and_reorders_documents_within_work() {
    let pool = test_pool().await;
    sqlx::query(
        "INSERT INTO writer_works (id, title, order_index, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind("work-1")
    .bind("作品")
    .bind(0_i64)
    .bind("2026-01-01T00:00:00Z")
    .bind("2026-01-01T00:00:00Z")
    .execute(&pool)
    .await
    .expect("work");

    let service = DocumentService::new(&pool);
    let mut ids = Vec::new();

    for (index, title) in ["第一章", "第二章", "第三章"].iter().enumerate() {
        let created = service
            .create(CreateDocumentInput {
                work_id: Some("work-1".to_string()),
                title: Some((*title).to_string()),
                folder_id: None,
                content_json: Some(content("正文")),
            })
            .await
            .expect("create");

        assert_eq!(created.sort_order, index as i64);
        ids.push(created.id);
    }

    let before = service
        .list(ListDocumentsInput {
            work_id: Some("work-1".to_string()),
            folder_id: None,
            status: None,
            scope: None,
            query: None,
            limit: Some(10),
        })
        .await
        .expect("list");
    assert_eq!(
        before.iter().map(|doc| doc.id.as_str()).collect::<Vec<_>>(),
        ids.iter().map(String::as_str).collect::<Vec<_>>()
    );

    service
        .reorder(ReorderDocumentsInput {
            work_id: "work-1".to_string(),
            ordered_ids: vec![ids[2].clone(), ids[0].clone(), ids[1].clone()],
        })
        .await
        .expect("reorder");

    let after = service
        .list(ListDocumentsInput {
            work_id: Some("work-1".to_string()),
            folder_id: None,
            status: None,
            scope: None,
            query: None,
            limit: Some(10),
        })
        .await
        .expect("list");
    assert_eq!(
        after.iter().map(|doc| doc.id.as_str()).collect::<Vec<_>>(),
        vec![ids[2].as_str(), ids[0].as_str(), ids[1].as_str()]
    );

    let error = service
        .reorder(ReorderDocumentsInput {
            work_id: "work-1".to_string(),
            ordered_ids: vec![ids[0].clone(), "missing".to_string()],
        })
        .await
        .expect_err("missing document");
    assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");
}

#[tokio::test]
async fn lists_lightweight_tree_and_filters_by_title() {
    let pool = test_pool().await;
    sqlx::query(
        "INSERT INTO writer_works (id, title, order_index, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind("work-1")
    .bind("作品")
    .bind(0_i64)
    .bind("2026-01-01T00:00:00Z")
    .bind("2026-01-01T00:00:00Z")
    .execute(&pool)
    .await
    .expect("work");

    let service = DocumentService::new(&pool);
    for title in ["第一章", "第二章"] {
        service
            .create(CreateDocumentInput {
                work_id: Some("work-1".to_string()),
                title: Some(title.to_string()),
                folder_id: None,
                content_json: Some(content("正文")),
            })
            .await
            .expect("create");
    }

    let tree = service
        .tree(ListDocumentTreeInput {
            work_id: "work-1".to_string(),
            query: None,
        })
        .await
        .expect("tree");
    assert_eq!(tree.len(), 2);
    assert_eq!(tree[0].title, "第一章");
    assert_eq!(tree[0].work_id, "work-1");
    assert_eq!(tree[0].sort_order, 0);
    assert_eq!(tree[0].word_count, 2);

    let filtered = service
        .tree(ListDocumentTreeInput {
            work_id: "work-1".to_string(),
            query: Some("第二".to_string()),
        })
        .await
        .expect("filtered tree");
    assert_eq!(filtered.len(), 1);
    assert_eq!(filtered[0].title, "第二章");
}

#[tokio::test]
async fn rejects_invalid_content_title_and_missing_folder() {
    let pool = test_pool().await;
    let service = DocumentService::new(&pool);

    let error = service
        .create(CreateDocumentInput {
            work_id: None,
            title: None,
            folder_id: None,
            content_json: Some(json!({ "type": "paragraph" })),
        })
        .await
        .expect_err("bad content");
    assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");

    let error = service
        .create(CreateDocumentInput {
            work_id: None,
            title: Some("长".repeat(201)),
            folder_id: None,
            content_json: None,
        })
        .await
        .expect_err("bad title");
    assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");

    let error = service
        .create(CreateDocumentInput {
            work_id: None,
            title: None,
            folder_id: Some("missing".to_string()),
            content_json: None,
        })
        .await
        .expect_err("missing folder");
    assert_eq!(error.code(), "DOCUMENT_FOLDER_NOT_FOUND");
}

#[tokio::test]
async fn outline_documents_are_separated_from_chapters() {
    use crate::application::characters::{CharacterService, CreateCharacterInput};
    use crate::application::writer_works::{CreateWriterWorkInput, WriterWorkService};

    let pool = test_pool().await;
    let work_id = WriterWorkService::new(&pool)
        .create(CreateWriterWorkInput {
            title: "大纲测试".to_string(),
            author: None,
            description: None,
        })
        .await
        .expect("work")
        .work
        .id;
    let service = DocumentService::new(&pool);

    let create = |title: &str, kind: Option<&str>| {
        let service = DocumentService::new(&pool);
        let work_id = work_id.clone();
        let title = title.to_string();
        let kind = kind.map(str::to_string);
        async move {
            service
                .create_with_outline_kind(
                    CreateDocumentInput {
                        work_id: Some(work_id),
                        title: Some(title),
                        folder_id: None,
                        content_json: Some(content("正文内容")),
                    },
                    kind,
                )
                .await
                .expect("create")
        }
    };

    let chapter = create("第一章", None).await;
    let legacy_chapter = create("旧绑定章节", None).await;
    let outline = create("作品大纲", Some("work")).await;
    // 角色设定本身是大纲文档；内部先用 other 承载，绑定后显示为 character。
    let profile = create("墨鱼设定", Some("other")).await;

    CharacterService::new(&pool)
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "墨鱼".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: Some(profile.id.clone()),
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect("character");

    // 旧数据：角色绑定到正式章节。章节仍属于章节，不会进入大纲。
    CharacterService::new(&pool)
        .create(CreateCharacterInput {
            work_id: work_id.clone(),
            group_id: None,
            name: "旭明".to_string(),
            tagline: String::new(),
            aliases: Vec::new(),
            intro_json: None,
            attributes: Vec::new(),
            profile_document_id: Some(legacy_chapter.id.clone()),
            color: String::new(),
            tags: Vec::new(),
        })
        .await
        .expect("legacy character");

    // 大纲列表只包含大纲文档；被角色绑定的条目归为 character。
    let mut items = service.outline(&work_id).await.expect("outline");
    items.sort_by(|a, b| a.title.cmp(&b.title));
    assert_eq!(items.len(), 2);
    assert_eq!(
        items
            .iter()
            .find(|item| item.id == outline.id)
            .expect("outline item")
            .category,
        "work"
    );
    assert_eq!(
        items
            .iter()
            .find(|item| item.id == profile.id)
            .expect("profile item")
            .category,
        "character"
    );
    assert!(items.iter().all(|item| item.id != legacy_chapter.id));

    // 章节目录、章节列表与字数合计都不受角色绑定影响：只排除大纲文档。
    let tree = service
        .tree(ListDocumentTreeInput {
            work_id: work_id.clone(),
            query: None,
        })
        .await
        .expect("tree");
    assert_eq!(tree.len(), 2);
    assert!(tree.iter().any(|item| item.id == chapter.id));
    assert!(tree.iter().any(|item| item.id == legacy_chapter.id));

    let list = service
        .list(ListDocumentsInput {
            work_id: Some(work_id.clone()),
            folder_id: None,
            status: Some("active".to_string()),
            scope: None,
            query: None,
            limit: Some(20),
        })
        .await
        .expect("list");
    assert_eq!(list.len(), 2);
    assert!(list.iter().any(|item| item.id == legacy_chapter.id));

    let total = service
        .total_word_count(Some(&work_id))
        .await
        .expect("total");
    assert_eq!(total, chapter.word_count + legacy_chapter.word_count);

    // 非法分类直接拒绝。
    let error = service
        .create_with_outline_kind(
            CreateDocumentInput {
                work_id: Some(work_id.clone()),
                title: Some("坏分类".to_string()),
                folder_id: None,
                content_json: None,
            },
            Some("character".to_string()),
        )
        .await
        .expect_err("invalid kind");
    assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");
}

#[tokio::test]
async fn recycle_bin_lists_are_scoped_by_chapter_and_outline() {
    let pool = test_pool().await;
    let service = DocumentService::new(&pool);

    let chapter = service
        .create(CreateDocumentInput {
            work_id: None,
            title: Some("第一章".to_string()),
            folder_id: None,
            content_json: None,
        })
        .await
        .expect("chapter");
    let outline = service
        .create_with_outline_kind(
            CreateDocumentInput {
                work_id: None,
                title: Some("作品大纲".to_string()),
                folder_id: None,
                content_json: None,
            },
            Some("work".to_string()),
        )
        .await
        .expect("outline");

    service.delete(&chapter.id).await.expect("delete chapter");
    service.delete(&outline.id).await.expect("delete outline");

    let chapters = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: None,
            status: Some("deleted".to_string()),
            scope: Some("chapter".to_string()),
            query: None,
            limit: Some(20),
        })
        .await
        .expect("chapter trash");
    assert_eq!(chapters.len(), 1);
    assert_eq!(chapters[0].id, chapter.id);

    let outlines = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: None,
            status: Some("deleted".to_string()),
            scope: Some("outline".to_string()),
            query: None,
            limit: Some(20),
        })
        .await
        .expect("outline trash");
    assert_eq!(outlines.len(), 1);
    assert_eq!(outlines[0].id, outline.id);

    // 省略 scope 时保留旧行为：回收站返回全部文档。
    let all = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: None,
            status: Some("deleted".to_string()),
            scope: None,
            query: None,
            limit: Some(20),
        })
        .await
        .expect("all trash");
    assert_eq!(all.len(), 2);

    // 活动列表不会把大纲当成章节。
    let active = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: None,
            status: Some("active".to_string()),
            scope: Some("chapter".to_string()),
            query: None,
            limit: Some(20),
        })
        .await
        .expect("active");
    assert!(active.is_empty());

    // 非法 scope 直接拒绝。
    let error = service
        .list(ListDocumentsInput {
            work_id: None,
            folder_id: None,
            status: Some("deleted".to_string()),
            scope: Some("all".to_string()),
            query: None,
            limit: Some(20),
        })
        .await
        .expect_err("invalid scope");
    assert_eq!(error.code(), "DOCUMENT_INVALID_INPUT");
}

#[tokio::test]
async fn lists_recent_active_chapters_with_work_title() {
    let pool = test_pool().await;

    for (id, title, hidden_at, deleted_at) in [
        ("work-1", "作品一", None, None),
        ("work-2", "隐藏作品", Some("2026-01-01T00:00:00Z"), None),
        ("work-3", "删除作品", None, Some("2026-01-01T00:00:00Z")),
    ] {
        sqlx::query(
            "INSERT INTO writer_works
             (id, title, order_index, hidden_at, deleted_at, created_at, updated_at)
             VALUES (?, ?, 0, ?, ?, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .bind(id)
        .bind(title)
        .bind(hidden_at)
        .bind(deleted_at)
        .execute(&pool)
        .await
        .expect("work");
    }

    for (id, work_id, title, updated_at, deleted_at, outline_kind) in [
        (
            "doc-1",
            "work-1",
            "第一章",
            "2026-03-01T00:00:00Z",
            None,
            None,
        ),
        (
            "doc-2",
            "work-1",
            "第二章",
            "2026-03-03T00:00:00Z",
            None,
            None,
        ),
        (
            "doc-3",
            "work-2",
            "隐藏章节",
            "2026-03-04T00:00:00Z",
            None,
            None,
        ),
        (
            "doc-4",
            "work-3",
            "删除作品的章节",
            "2026-03-05T00:00:00Z",
            None,
            None,
        ),
        (
            "doc-5",
            "work-1",
            "已删除章节",
            "2026-03-06T00:00:00Z",
            Some("2026-03-06T00:00:00Z"),
            None,
        ),
        (
            "doc-6",
            "work-1",
            "大纲",
            "2026-03-07T00:00:00Z",
            None,
            Some("work"),
        ),
    ] {
        sqlx::query(
            "INSERT INTO documents
             (id, work_id, title, content_json, content_text, word_count, revision,
              sort_order, created_at, updated_at, deleted_at, outline_kind)
             VALUES (?, ?, ?, '{\"type\":\"doc\"}', '正文', 10, 0, 0,
                     '2026-01-01T00:00:00Z', ?, ?, ?)",
        )
        .bind(id)
        .bind(work_id)
        .bind(title)
        .bind(updated_at)
        .bind(deleted_at)
        .bind(outline_kind)
        .execute(&pool)
        .await
        .expect("document");
    }

    let recent = DocumentService::new(&pool)
        .list_recent(Some(5))
        .await
        .expect("recent");

    assert_eq!(
        recent
            .iter()
            .map(|item| item.id.as_str())
            .collect::<Vec<_>>(),
        vec!["doc-2", "doc-1"]
    );
    assert_eq!(recent[0].work_title, "作品一");
    assert_eq!(recent[0].title, "第二章");
    assert_eq!(recent[0].word_count, 10);
}
