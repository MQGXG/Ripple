use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::document::{DocumentFolder, DocumentFolderSummary};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct DocumentFolderBasicRow {
    id: String,
    work_id: Option<String>,
    parent_id: Option<String>,
    name: String,
    sort_order: i64,
    created_at: String,
    updated_at: String,
}

impl From<DocumentFolderBasicRow> for DocumentFolder {
    fn from(row: DocumentFolderBasicRow) -> Self {
        Self {
            id: row.id,
            work_id: row.work_id,
            parent_id: row.parent_id,
            name: row.name,
            sort_order: row.sort_order,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct DocumentFolderRow {
    id: String,
    work_id: Option<String>,
    parent_id: Option<String>,
    name: String,
    sort_order: i64,
    created_at: String,
    updated_at: String,
    document_count: i64,
}

impl From<DocumentFolderRow> for DocumentFolderSummary {
    fn from(row: DocumentFolderRow) -> Self {
        Self {
            folder: DocumentFolder {
                id: row.id,
                work_id: row.work_id,
                parent_id: row.parent_id,
                name: row.name,
                sort_order: row.sort_order,
                created_at: row.created_at,
                updated_at: row.updated_at,
            },
            document_count: row.document_count,
        }
    }
}

pub struct DocumentFolderRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentFolderRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        work_id: Option<&str>,
    ) -> Result<Vec<DocumentFolderSummary>, AppError> {
        let mut sql = String::from(
            "SELECT f.id, f.work_id, f.parent_id, f.name, f.order_index AS sort_order,
                    f.created_at, f.updated_at,
                    (SELECT COUNT(*) FROM documents d
                     WHERE d.folder_id = f.id AND d.deleted_at IS NULL) AS document_count
             FROM document_folders f WHERE 1 = 1",
        );

        if work_id.is_some() {
            sql.push_str(" AND f.work_id = ?");
        }

        sql.push_str(" ORDER BY f.parent_id IS NOT NULL, f.parent_id, f.order_index, f.created_at");

        let mut query = sqlx::query_as::<_, DocumentFolderRow>(&sql);

        if let Some(work_id) = work_id {
            query = query.bind(work_id);
        }

        let rows = query.fetch_all(self.pool).await?;
        Ok(rows.into_iter().map(DocumentFolderSummary::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<DocumentFolder>, AppError> {
        let row: Option<DocumentFolderBasicRow> = sqlx::query_as(
            "SELECT id, work_id, parent_id, name, order_index AS sort_order,
                        created_at, updated_at
                 FROM document_folders WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(DocumentFolder::from))
    }

    pub async fn get_summary(&self, id: &str) -> Result<Option<DocumentFolderSummary>, AppError> {
        let row: Option<DocumentFolderRow> = sqlx::query_as(
            "SELECT f.id, f.work_id, f.parent_id, f.name, f.order_index AS sort_order,
                    f.created_at, f.updated_at,
                    (SELECT COUNT(*) FROM documents d
                     WHERE d.folder_id = f.id AND d.deleted_at IS NULL) AS document_count
             FROM document_folders f WHERE f.id = ?",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(DocumentFolderSummary::from))
    }

    pub async fn name_exists(
        &self,
        work_id: Option<&str>,
        parent_id: Option<&str>,
        name: &str,
        exclude_id: Option<&str>,
    ) -> Result<bool, AppError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM document_folders
             WHERE work_id IS ? AND parent_id IS ? AND LOWER(name) = LOWER(?)
               AND (? IS NULL OR id <> ?)",
        )
        .bind(work_id)
        .bind(parent_id)
        .bind(name)
        .bind(exclude_id)
        .bind(exclude_id)
        .fetch_one(self.pool)
        .await?;

        Ok(count > 0)
    }

    pub async fn next_sort_order(
        &self,
        work_id: Option<&str>,
        parent_id: Option<&str>,
    ) -> Result<i64, AppError> {
        let (next,): (i64,) = sqlx::query_as(
            "SELECT COALESCE(MAX(order_index), -1) + 1
             FROM document_folders WHERE work_id IS ? AND parent_id IS ?",
        )
        .bind(work_id)
        .bind(parent_id)
        .fetch_one(self.pool)
        .await?;

        Ok(next)
    }

    /// 返回文件夹自身所在深度；根文件夹为 1，不存在为 0。
    pub async fn depth(&self, id: &str) -> Result<i64, AppError> {
        let (depth,): (i64,) = sqlx::query_as(
            "WITH RECURSIVE chain(id, parent_id, depth) AS (
                 SELECT id, parent_id, 1 FROM document_folders WHERE id = ?
                 UNION ALL
                 SELECT f.id, f.parent_id, chain.depth + 1
                 FROM document_folders f
                 JOIN chain ON f.id = chain.parent_id
             )
             SELECT COALESCE(MAX(depth), 0) FROM chain",
        )
        .bind(id)
        .fetch_one(self.pool)
        .await?;

        Ok(depth)
    }

    #[cfg(test)]
    pub async fn create(&self, folder: &DocumentFolder) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::create_in(&mut conn, folder).await
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        folder: &DocumentFolder,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO document_folders
             (id, work_id, parent_id, name, order_index, created_at, updated_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&folder.id)
        .bind(&folder.work_id)
        .bind(&folder.parent_id)
        .bind(&folder.name)
        .bind(folder.sort_order)
        .bind(&folder.created_at)
        .bind(&folder.updated_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    #[cfg(test)]
    pub async fn rename(&self, id: &str, name: &str, updated_at: &str) -> Result<bool, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::rename_in(&mut conn, id, name, updated_at).await
    }

    pub async fn rename_in(
        conn: &mut SqliteConnection,
        id: &str,
        name: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result =
            sqlx::query("UPDATE document_folders SET name = ?, updated_at = ? WHERE id = ?")
                .bind(name)
                .bind(updated_at)
                .bind(id)
                .execute(&mut *conn)
                .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_by_work_in(
        conn: &mut SqliteConnection,
        work_id: &str,
    ) -> Result<(), AppError> {
        sqlx::query("DELETE FROM document_folders WHERE work_id = ?")
            .bind(work_id)
            .execute(&mut *conn)
            .await?;

        Ok(())
    }

    #[cfg(test)]
    pub async fn delete_with_documents(&self, id: &str) -> Result<Option<i64>, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::delete_with_documents_in(&mut conn, id).await
    }

    /// 删除文件夹及其子树；子树内文档先移动到未分组。
    /// 返回移动的文档数；文件夹不存在时返回 `None`。
    pub async fn delete_with_documents_in(
        conn: &mut SqliteConnection,
        id: &str,
    ) -> Result<Option<i64>, AppError> {
        let moved = sqlx::query(
            "WITH RECURSIVE subtree(id) AS (
                 SELECT id FROM document_folders WHERE id = ?
                 UNION ALL
                 SELECT f.id FROM document_folders f
                 JOIN subtree s ON f.parent_id = s.id
             )
             UPDATE documents SET folder_id = NULL
             WHERE folder_id IN (SELECT id FROM subtree)",
        )
        .bind(id)
        .execute(&mut *conn)
        .await?;

        let deleted = sqlx::query(
            "WITH RECURSIVE subtree(id) AS (
                 SELECT id FROM document_folders WHERE id = ?
                 UNION ALL
                 SELECT f.id FROM document_folders f
                 JOIN subtree s ON f.parent_id = s.id
             )
             DELETE FROM document_folders WHERE id IN (SELECT id FROM subtree)",
        )
        .bind(id)
        .execute(&mut *conn)
        .await?;

        if deleted.rows_affected() == 0 {
            return Ok(None);
        }

        Ok(Some(moved.rows_affected() as i64))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document::EMPTY_DOCUMENT_JSON;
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

    fn folder(id: &str, parent_id: Option<&str>, name: &str, sort_order: i64) -> DocumentFolder {
        DocumentFolder {
            id: id.to_string(),
            work_id: None,
            parent_id: parent_id.map(str::to_string),
            name: name.to_string(),
            sort_order,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    async fn seed_document(pool: &SqlitePool, id: &str, folder_id: Option<&str>) {
        sqlx::query(
            "INSERT INTO documents
             (id, folder_id, title, content_json, content_text, word_count, revision, created_at, updated_at)
             VALUES (?, ?, '文档', ?, '', 0, 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .bind(id)
        .bind(folder_id)
        .bind(EMPTY_DOCUMENT_JSON)
        .execute(pool)
        .await
        .expect("seed document");
    }

    #[tokio::test]
    async fn creates_lists_and_counts_folders() {
        let pool = test_pool().await;
        let repo = DocumentFolderRepository::new(&pool);

        repo.create(&folder("root", None, "写作", 0))
            .await
            .expect("root");
        repo.create(&folder("child", Some("root"), "长篇", 0))
            .await
            .expect("child");
        seed_document(&pool, "doc-1", Some("root")).await;
        seed_document(&pool, "doc-2", Some("child")).await;
        seed_document(&pool, "doc-3", None).await;

        let list = repo.list(None).await.expect("list");
        assert_eq!(list.len(), 2);
        let root = list
            .iter()
            .find(|item| item.folder.id == "root")
            .expect("root summary");
        assert_eq!(root.document_count, 1);
        let child = list
            .iter()
            .find(|item| item.folder.id == "child")
            .expect("child summary");
        assert_eq!(child.document_count, 1);

        assert_eq!(repo.depth("root").await.expect("root depth"), 1);
        assert_eq!(repo.depth("child").await.expect("child depth"), 2);
        assert_eq!(repo.depth("missing").await.expect("missing depth"), 0);
        assert_eq!(
            repo.next_sort_order(None, None).await.expect("root order"),
            1
        );
        assert_eq!(
            repo.next_sort_order(None, Some("root"))
                .await
                .expect("child order"),
            1
        );
    }

    #[tokio::test]
    async fn detects_duplicate_names_per_parent() {
        let pool = test_pool().await;
        let repo = DocumentFolderRepository::new(&pool);

        repo.create(&folder("root", None, "Writing", 0))
            .await
            .expect("root");
        assert!(repo
            .name_exists(None, None, "writing", None)
            .await
            .expect("duplicate"));
        assert!(!repo
            .name_exists(None, None, "writing", Some("root"))
            .await
            .expect("exclude"));
        assert!(!repo
            .name_exists(None, Some("root"), "writing", None)
            .await
            .expect("different parent"));
    }

    #[tokio::test]
    async fn renames_and_deletes_subtree_moving_documents_to_ungrouped() {
        let pool = test_pool().await;
        let repo = DocumentFolderRepository::new(&pool);

        repo.create(&folder("root", None, "写作", 0))
            .await
            .expect("root");
        repo.create(&folder("child", Some("root"), "长篇", 0))
            .await
            .expect("child");
        seed_document(&pool, "doc-1", Some("root")).await;
        seed_document(&pool, "doc-2", Some("child")).await;

        assert!(repo
            .rename("root", "新名字", "2026-02-01T00:00:00Z")
            .await
            .expect("rename"));
        assert_eq!(
            repo.get("root").await.expect("get").expect("folder").name,
            "新名字"
        );

        let moved = repo
            .delete_with_documents("root")
            .await
            .expect("delete")
            .expect("found");
        assert_eq!(moved, 2);
        assert!(repo.get("root").await.expect("get").is_none());
        assert!(repo.get("child").await.expect("get").is_none());

        let rows: Vec<(Option<String>,)> =
            sqlx::query_as("SELECT folder_id FROM documents ORDER BY id")
                .fetch_all(&pool)
                .await
                .expect("documents");
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().all(|(folder_id,)| folder_id.is_none()));

        assert!(repo
            .delete_with_documents("missing")
            .await
            .expect("missing")
            .is_none());
    }
}
