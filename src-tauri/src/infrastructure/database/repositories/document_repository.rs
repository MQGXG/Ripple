use sqlx::{SqliteConnection, SqlitePool};
use std::collections::HashMap;

use crate::domain::document::{Document, DocumentStatus, DocumentSummary, DocumentTreeItem};
use crate::error::AppError;

#[derive(Debug, Clone, Copy)]
pub enum DocumentFolderFilter<'a> {
    All,
    Ungrouped,
    Folder(&'a str),
}

#[derive(sqlx::FromRow)]
struct DocumentRow {
    id: String,
    work_id: Option<String>,
    folder_id: Option<String>,
    title: String,
    content_json: String,
    content_text: String,
    word_count: i64,
    revision: i64,
    sort_order: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<DocumentRow> for Document {
    fn from(row: DocumentRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            folder_id: row.folder_id,
            title: row.title,
            content_json: row.content_json,
            content_text: row.content_text,
            word_count: row.word_count,
            revision: row.revision,
            sort_order: row.sort_order,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct DocumentSummaryRow {
    id: String,
    work_id: Option<String>,
    folder_id: Option<String>,
    title: String,
    preview: String,
    word_count: i64,
    revision: i64,
    sort_order: i64,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<DocumentSummaryRow> for DocumentSummary {
    fn from(row: DocumentSummaryRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            folder_id: row.folder_id,
            title: row.title,
            preview: row.preview,
            word_count: row.word_count,
            revision: row.revision,
            sort_order: row.sort_order,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT id, work_id, folder_id, title, content_json, content_text,
        word_count, revision, sort_order, created_at, updated_at, deleted_at
 FROM documents";

const SUMMARY_COLUMNS: &str = "SELECT id, work_id, folder_id, title,
        substr(content_text, 1, 200) AS preview,
        word_count, revision, sort_order, created_at, updated_at, deleted_at
 FROM documents";

#[derive(sqlx::FromRow)]
struct DocumentTreeRow {
    id: String,
    work_id: String,
    folder_id: Option<String>,
    title: String,
    sort_order: i64,
    word_count: i64,
    created_at: String,
    updated_at: String,
}

impl From<DocumentTreeRow> for DocumentTreeItem {
    fn from(row: DocumentTreeRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            folder_id: row.folder_id,
            title: row.title,
            sort_order: row.sort_order,
            word_count: row.word_count,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub struct DocumentRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        work_id: Option<&str>,
        folder: DocumentFolderFilter<'_>,
        status: DocumentStatus,
        query_text: Option<&str>,
        limit: i64,
    ) -> Result<Vec<DocumentSummary>, AppError> {
        let mut sql = String::from(SUMMARY_COLUMNS);
        sql.push_str(" WHERE 1 = 1");

        if work_id.is_some() {
            sql.push_str(" AND work_id = ?");
        }

        match status {
            DocumentStatus::Active => sql.push_str(" AND deleted_at IS NULL"),
            DocumentStatus::Deleted => sql.push_str(" AND deleted_at IS NOT NULL"),
        }

        match folder {
            DocumentFolderFilter::All => {}
            DocumentFolderFilter::Ungrouped => sql.push_str(" AND folder_id IS NULL"),
            DocumentFolderFilter::Folder(_) => sql.push_str(" AND folder_id = ?"),
        }

        if query_text.is_some() {
            sql.push_str(" AND title LIKE ? ESCAPE '\\'");
        }

        match status {
            DocumentStatus::Active => {
                sql.push_str(" ORDER BY sort_order ASC, created_at ASC, id ASC LIMIT ?")
            }
            DocumentStatus::Deleted => sql.push_str(" ORDER BY deleted_at DESC, id DESC LIMIT ?"),
        }

        let mut query = sqlx::query_as::<_, DocumentSummaryRow>(&sql);

        if let Some(work_id) = work_id {
            query = query.bind(work_id);
        }

        if let DocumentFolderFilter::Folder(folder_id) = folder {
            query = query.bind(folder_id);
        }

        if let Some(query_text) = query_text {
            query = query.bind(like_pattern(query_text));
        }

        query = query.bind(limit);

        let rows = query.fetch_all(self.pool).await?;
        Ok(rows.into_iter().map(DocumentSummary::from).collect())
    }

    /// 作品目录的轻量列表：不读取 content_text / preview，避免长作品把正文带进目录。
    pub async fn list_tree(
        &self,
        work_id: &str,
        query_text: Option<&str>,
    ) -> Result<Vec<DocumentTreeItem>, AppError> {
        let mut sql = String::from(
            "SELECT id, work_id, folder_id, title, sort_order, word_count, created_at, updated_at
             FROM documents
             WHERE work_id = ? AND deleted_at IS NULL",
        );

        if query_text.is_some() {
            sql.push_str(" AND title LIKE ? ESCAPE '\\'");
        }

        // 多取 1 行用于 application 层判断是否超过上限。
        sql.push_str(" ORDER BY sort_order ASC, created_at ASC, id ASC LIMIT 10001");

        let mut query = sqlx::query_as::<_, DocumentTreeRow>(&sql).bind(work_id);

        if let Some(query_text) = query_text {
            query = query.bind(like_pattern(query_text));
        }

        let rows = query.fetch_all(self.pool).await?;
        Ok(rows.into_iter().map(DocumentTreeItem::from).collect())
    }

    /// 未删除文档的字数合计。传入作品时只统计该作品。
    pub async fn total_word_count(&self, work_id: Option<&str>) -> Result<i64, AppError> {
        let (total,): (i64,) =
            match work_id {
                Some(work_id) => {
                    sqlx::query_as(
                        "SELECT COALESCE(SUM(word_count), 0) FROM documents
                     WHERE deleted_at IS NULL AND work_id = ?",
                    )
                    .bind(work_id)
                    .fetch_one(self.pool)
                    .await?
                }
                None => sqlx::query_as(
                    "SELECT COALESCE(SUM(word_count), 0) FROM documents WHERE deleted_at IS NULL",
                )
                .fetch_one(self.pool)
                .await?,
            };

        Ok(total)
    }

    pub async fn get(&self, id: &str) -> Result<Option<Document>, AppError> {
        let row: Option<DocumentRow> = sqlx::query_as(&format!(
            "{SELECT_COLUMNS} WHERE id = ? AND deleted_at IS NULL"
        ))
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(Document::from))
    }

    pub async fn get_any(&self, id: &str) -> Result<Option<Document>, AppError> {
        let row: Option<DocumentRow> = sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE id = ?"))
            .bind(id)
            .fetch_optional(self.pool)
            .await?;

        Ok(row.map(Document::from))
    }

    pub async fn get_summary(&self, id: &str) -> Result<Option<DocumentSummary>, AppError> {
        let row: Option<DocumentSummaryRow> = sqlx::query_as(&format!(
            "{SUMMARY_COLUMNS} WHERE id = ? AND deleted_at IS NULL"
        ))
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(DocumentSummary::from))
    }

    #[cfg(test)]
    pub async fn create(&self, document: &Document) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::create_in(&mut conn, document).await
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        document: &Document,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO documents
             (id, work_id, folder_id, title, content_json, content_text, word_count,
              revision, sort_order, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&document.id)
        .bind(&document.work_id)
        .bind(&document.folder_id)
        .bind(&document.title)
        .bind(&document.content_json)
        .bind(&document.content_text)
        .bind(document.word_count)
        .bind(document.revision)
        .bind(document.sort_order)
        .bind(&document.created_at)
        .bind(&document.updated_at)
        .bind(&document.deleted_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    /// 新章节追加到当前作品末尾；不依赖客户端传入顺序。
    pub async fn next_sort_order_in(
        conn: &mut SqliteConnection,
        work_id: Option<&str>,
    ) -> Result<i64, AppError> {
        let (next,): (i64,) =
            match work_id {
                Some(work_id) => {
                    sqlx::query_as(
                        "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM documents WHERE work_id = ?",
                    )
                    .bind(work_id)
                    .fetch_one(&mut *conn)
                    .await?
                }
                None => sqlx::query_as(
                    "SELECT COALESCE(MAX(sort_order), -1) + 1 FROM documents WHERE work_id IS NULL",
                )
                .fetch_one(&mut *conn)
                .await?,
            };

        Ok(next)
    }

    /// 把指定章节重新分配为它们当前占用的排序槽位。
    /// 只调整传入章节，保留其它章节（例如未在当前目录显示）的相对位置。
    pub async fn reorder_in(
        conn: &mut SqliteConnection,
        work_id: &str,
        ordered_ids: &[String],
    ) -> Result<bool, AppError> {
        let rows: Vec<(String, i64)> = sqlx::query_as(
            "SELECT id, sort_order FROM documents
             WHERE work_id = ? AND deleted_at IS NULL",
        )
        .bind(work_id)
        .fetch_all(&mut *conn)
        .await?;

        let current: HashMap<&str, i64> = rows
            .iter()
            .map(|(id, sort_order)| (id.as_str(), *sort_order))
            .collect();

        let mut slots = Vec::with_capacity(ordered_ids.len());

        for id in ordered_ids {
            let Some(sort_order) = current.get(id.as_str()) else {
                return Ok(false);
            };
            slots.push(*sort_order);
        }

        slots.sort_unstable();

        for (id, sort_order) in ordered_ids.iter().zip(slots) {
            sqlx::query(
                "UPDATE documents SET sort_order = ?
                 WHERE id = ? AND work_id = ? AND deleted_at IS NULL",
            )
            .bind(sort_order)
            .bind(id)
            .bind(work_id)
            .execute(&mut *conn)
            .await?;
        }

        Ok(true)
    }

    #[cfg(test)]
    pub async fn update_content(
        &self,
        id: &str,
        base_revision: i64,
        content_json: &str,
        content_text: &str,
        word_count: i64,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::update_content_in(
            &mut conn,
            id,
            base_revision,
            content_json,
            content_text,
            word_count,
            updated_at,
        )
        .await
    }

    /// 乐观锁更新正文；旧 revision 返回 false，不写任何字段。
    pub async fn update_content_in(
        conn: &mut SqliteConnection,
        id: &str,
        base_revision: i64,
        content_json: &str,
        content_text: &str,
        word_count: i64,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE documents
             SET content_json = ?, content_text = ?, word_count = ?,
                 revision = revision + 1, updated_at = ?
             WHERE id = ? AND revision = ? AND deleted_at IS NULL",
        )
        .bind(content_json)
        .bind(content_text)
        .bind(word_count)
        .bind(updated_at)
        .bind(id)
        .bind(base_revision)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn rename(&self, id: &str, title: &str, updated_at: &str) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::rename_in(&mut conn, id, title, updated_at).await
    }

    pub async fn rename_in(
        conn: &mut SqliteConnection,
        id: &str,
        title: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE documents SET title = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(title)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn move_to_folder(
        &self,
        id: &str,
        folder_id: Option<&str>,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::move_to_folder_in(&mut conn, id, folder_id, updated_at).await
    }

    pub async fn move_to_folder_in(
        conn: &mut SqliteConnection,
        id: &str,
        folder_id: Option<&str>,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE documents SET folder_id = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(folder_id)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn soft_delete(&self, id: &str, deleted_at: &str) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::soft_delete_in(&mut conn, id, deleted_at).await
    }

    pub async fn soft_delete_in(
        conn: &mut SqliteConnection,
        id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE documents SET deleted_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn restore(&self, id: &str, updated_at: &str) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::restore_in(&mut conn, id, updated_at).await
    }

    pub async fn restore_in(
        conn: &mut SqliteConnection,
        id: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE documents SET deleted_at = NULL, updated_at = ?
             WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    #[cfg(test)]
    pub async fn hard_delete(&self, id: &str) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::hard_delete_in(&mut conn, id).await
    }

    pub async fn delete_by_work_in(
        conn: &mut SqliteConnection,
        work_id: &str,
    ) -> Result<(), AppError> {
        sqlx::query(
            "DELETE FROM document_versions
             WHERE document_id IN (SELECT id FROM documents WHERE work_id = ?)",
        )
        .bind(work_id)
        .execute(&mut *conn)
        .await?;

        sqlx::query(
            "DELETE FROM document_assets
             WHERE document_id IN (SELECT id FROM documents WHERE work_id = ?)",
        )
        .bind(work_id)
        .execute(&mut *conn)
        .await?;

        sqlx::query("DELETE FROM documents WHERE work_id = ?")
            .bind(work_id)
            .execute(&mut *conn)
            .await?;

        Ok(())
    }

    pub async fn hard_delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM documents WHERE id = ? AND deleted_at IS NOT NULL")
            .bind(id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

fn like_pattern(query: &str) -> String {
    let escaped = query
        .replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_");

    format!("%{escaped}%")
}

#[cfg(test)]
mod tests {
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
}
