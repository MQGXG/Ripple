use sqlx::{SqliteConnection, SqlitePool};
use std::collections::HashMap;

use crate::domain::document::{
    Document, DocumentScope, DocumentStatus, DocumentSummary, DocumentTreeItem, OutlineDocument,
    RecentDocument,
};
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

#[derive(sqlx::FromRow)]
struct RecentDocumentRow {
    id: String,
    work_id: String,
    work_title: String,
    title: String,
    preview: String,
    word_count: i64,
    updated_at: String,
}

impl From<RecentDocumentRow> for RecentDocument {
    fn from(row: RecentDocumentRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            work_title: row.work_title,
            title: row.title,
            preview: row.preview,
            word_count: row.word_count,
            updated_at: row.updated_at,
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

/// 章节视图只包含未归入大纲的文档。
/// 章节与大纲是两套独立内容：角色绑定只影响大纲分类，不改变章节归属。
const CHAPTER_ONLY: &str = " outline_kind IS NULL";

/// SQLite 单条语句的参数上限约 999，批量读取按 500 个 ID 分批。
const GET_MANY_CHUNK: usize = 500;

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

#[derive(sqlx::FromRow)]
struct OutlineDocumentRow {
    id: String,
    work_id: String,
    title: String,
    category: String,
    word_count: i64,
    sort_order: i64,
    created_at: String,
    updated_at: String,
}

impl From<OutlineDocumentRow> for OutlineDocument {
    fn from(row: OutlineDocumentRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            title: row.title,
            category: row.category,
            word_count: row.word_count,
            sort_order: row.sort_order,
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
        scope: Option<DocumentScope>,
        query_text: Option<&str>,
        limit: i64,
    ) -> Result<Vec<DocumentSummary>, AppError> {
        let mut sql = String::from(SUMMARY_COLUMNS);
        sql.push_str(" WHERE 1 = 1");

        if work_id.is_some() {
            sql.push_str(" AND work_id = ?");
        }

        match status {
            DocumentStatus::Active => {
                sql.push_str(" AND deleted_at IS NULL");
                // 活动列表默认只看章节；显式要求大纲时反过来。
                match scope {
                    Some(DocumentScope::Outline) => sql.push_str(" AND outline_kind IS NOT NULL"),
                    Some(DocumentScope::Chapter) | None => {
                        sql.push_str(" AND");
                        sql.push_str(CHAPTER_ONLY);
                    }
                }
            }
            DocumentStatus::Deleted => {
                sql.push_str(" AND deleted_at IS NOT NULL");
                // 回收站按模块分区；省略 scope 时保留旧行为，返回全部文档。
                match scope {
                    Some(DocumentScope::Chapter) => sql.push_str(" AND outline_kind IS NULL"),
                    Some(DocumentScope::Outline) => sql.push_str(" AND outline_kind IS NOT NULL"),
                    None => {}
                }
            }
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

    /// 首页「继续写作」：返回最近更新的活动章节，过滤已删除章节与已删除 / 隐藏作品。
    pub async fn list_recent(&self, limit: i64) -> Result<Vec<RecentDocument>, AppError> {
        let rows: Vec<RecentDocumentRow> = sqlx::query_as(
            "SELECT d.id, d.work_id, w.title AS work_title, d.title,
                    substr(d.content_text, 1, 200) AS preview,
                    d.word_count, d.updated_at
             FROM documents d
             JOIN writer_works w ON w.id = d.work_id
             WHERE d.deleted_at IS NULL
               AND d.outline_kind IS NULL
               AND w.deleted_at IS NULL
               AND w.hidden_at IS NULL
             ORDER BY d.updated_at DESC, d.id DESC
             LIMIT ?",
        )
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(RecentDocument::from).collect())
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
             WHERE work_id = ? AND deleted_at IS NULL AND",
        );
        sql.push_str(CHAPTER_ONLY);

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
        let (total,): (i64,) = match work_id {
            Some(work_id) => {
                sqlx::query_as(&format!(
                    "SELECT COALESCE(SUM(word_count), 0) FROM documents
                     WHERE deleted_at IS NULL AND work_id = ? AND{CHAPTER_ONLY}"
                ))
                .bind(work_id)
                .fetch_one(self.pool)
                .await?
            }
            None => {
                sqlx::query_as(&format!(
                    "SELECT COALESCE(SUM(word_count), 0) FROM documents
                     WHERE deleted_at IS NULL AND{CHAPTER_ONLY}"
                ))
                .fetch_one(self.pool)
                .await?
            }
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

    /// 按传入顺序批量读取文档；缺失或已删除的位置返回 `None`。
    /// 用于导出等需要一次取回大量章节、又必须保持顺序的场景。
    pub async fn get_many(&self, ids: &[String]) -> Result<Vec<Option<Document>>, AppError> {
        let mut documents = HashMap::with_capacity(ids.len());

        for chunk in ids.chunks(GET_MANY_CHUNK) {
            let placeholders = vec!["?"; chunk.len()].join(", ");
            let sql =
                format!("{SELECT_COLUMNS} WHERE id IN ({placeholders}) AND deleted_at IS NULL");
            let mut query = sqlx::query_as::<_, DocumentRow>(&sql);

            for id in chunk {
                query = query.bind(id.as_str());
            }

            for row in query.fetch_all(self.pool).await? {
                documents.insert(row.id.clone(), Document::from(row));
            }
        }

        Ok(ids.iter().map(|id| documents.remove(id)).collect())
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
        Self::create_with_kind_in(conn, document, None).await
    }

    /// 创建文档并写入大纲分类；`None` 表示普通章节。
    pub async fn create_with_kind_in(
        conn: &mut SqliteConnection,
        document: &Document,
        outline_kind: Option<&str>,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO documents
             (id, work_id, folder_id, title, content_json, content_text, word_count,
              revision, sort_order, created_at, updated_at, deleted_at, outline_kind)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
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
        .bind(outline_kind)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    /// 大纲列表：只包含显式归入大纲的文档；被角色绑定的条目降为 `character` 分类。
    pub async fn list_outline(&self, work_id: &str) -> Result<Vec<OutlineDocument>, AppError> {
        let rows: Vec<OutlineDocumentRow> = sqlx::query_as(
            "SELECT d.id, d.work_id, d.title, d.word_count, d.sort_order,
                    d.created_at, d.updated_at,
                    CASE WHEN EXISTS (
                        SELECT 1 FROM writer_characters c
                        WHERE c.profile_document_id = d.id AND c.deleted_at IS NULL
                    ) THEN 'character' ELSE d.outline_kind END AS category
             FROM documents d
             WHERE d.work_id = ? AND d.deleted_at IS NULL AND d.outline_kind IS NOT NULL
             ORDER BY d.updated_at DESC, d.id ASC",
        )
        .bind(work_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(OutlineDocument::from).collect())
    }

    /// 当前作品未删除章节数，用于导入容量校验；大纲与角色设定文档不占章节额度。
    pub async fn count_active_in(
        conn: &mut SqliteConnection,
        work_id: &str,
    ) -> Result<i64, AppError> {
        let (count,): (i64,) = sqlx::query_as(&format!(
            "SELECT COUNT(*) FROM documents WHERE work_id = ? AND deleted_at IS NULL AND{CHAPTER_ONLY}"
        ))
        .bind(work_id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(count)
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
#[path = "document_repository_tests.rs"]
mod tests;
