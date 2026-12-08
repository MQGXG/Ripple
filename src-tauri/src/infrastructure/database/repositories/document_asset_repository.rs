use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::document::DocumentAsset;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct DocumentAssetRow {
    id: String,
    document_id: String,
    relative_path: String,
    mime_type: Option<String>,
    created_at: String,
}

impl From<DocumentAssetRow> for DocumentAsset {
    fn from(row: DocumentAssetRow) -> Self {
        Self {
            id: row.id,
            document_id: row.document_id,
            relative_path: row.relative_path,
            mime_type: row.mime_type,
            created_at: row.created_at,
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT id, document_id, relative_path, mime_type, created_at
 FROM document_assets";

pub struct DocumentAssetRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentAssetRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_by_document(
        &self,
        document_id: &str,
    ) -> Result<Vec<DocumentAsset>, AppError> {
        let rows: Vec<DocumentAssetRow> = sqlx::query_as(&format!(
            "{SELECT_COLUMNS} WHERE document_id = ? ORDER BY created_at ASC, id ASC"
        ))
        .bind(document_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(DocumentAsset::from).collect())
    }

    pub async fn list_by_work(&self, work_id: &str) -> Result<Vec<DocumentAsset>, AppError> {
        let rows: Vec<DocumentAssetRow> = sqlx::query_as(
            "SELECT a.id, a.document_id, a.relative_path, a.mime_type, a.created_at
             FROM document_assets a
             JOIN documents d ON d.id = a.document_id
             WHERE d.work_id = ?
             ORDER BY a.created_at ASC, a.id ASC",
        )
        .bind(work_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(DocumentAsset::from).collect())
    }

    #[cfg(test)]
    pub async fn exists_for_document(
        &self,
        document_id: &str,
        relative_path: &str,
    ) -> Result<bool, AppError> {
        let (count,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM document_assets
             WHERE document_id = ? AND relative_path = ?",
        )
        .bind(document_id)
        .bind(relative_path)
        .fetch_one(self.pool)
        .await?;

        Ok(count > 0)
    }

    pub async fn get_by_document_and_path(
        &self,
        document_id: &str,
        relative_path: &str,
    ) -> Result<Option<DocumentAsset>, AppError> {
        let row: Option<DocumentAssetRow> = sqlx::query_as(&format!(
            "{SELECT_COLUMNS} WHERE document_id = ? AND relative_path = ? LIMIT 1"
        ))
        .bind(document_id)
        .bind(relative_path)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(DocumentAsset::from))
    }

    pub async fn count_by_path(&self, relative_path: &str) -> Result<i64, AppError> {
        let (count,): (i64,) =
            sqlx::query_as("SELECT COUNT(*) FROM document_assets WHERE relative_path = ?")
                .bind(relative_path)
                .fetch_one(self.pool)
                .await?;

        Ok(count)
    }

    #[cfg(test)]
    pub async fn create(&self, asset: &DocumentAsset) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::create_in(&mut conn, asset).await
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        asset: &DocumentAsset,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO document_assets
             (id, document_id, relative_path, mime_type, created_at)
             VALUES (?, ?, ?, ?, ?)",
        )
        .bind(&asset.id)
        .bind(&asset.document_id)
        .bind(&asset.relative_path)
        .bind(&asset.mime_type)
        .bind(&asset.created_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    #[cfg(test)]
    pub async fn delete_by_document(&self, document_id: &str) -> Result<u64, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::delete_by_document_in(&mut conn, document_id).await
    }

    pub async fn delete_by_document_in(
        conn: &mut SqliteConnection,
        document_id: &str,
    ) -> Result<u64, AppError> {
        let result = sqlx::query("DELETE FROM document_assets WHERE document_id = ?")
            .bind(document_id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document::{Document, EMPTY_DOCUMENT_JSON};
    use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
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

    async fn seed_document(pool: &SqlitePool, id: &str) {
        DocumentRepository::new(pool)
            .create(&Document {
                id: id.to_string(),
                work_id: None,
                folder_id: None,
                title: "文档".to_string(),
                content_json: EMPTY_DOCUMENT_JSON.to_string(),
                content_text: String::new(),
                word_count: 0,
                revision: 0,
                sort_order: 0,
                created_at: "2026-01-01T00:00:00Z".to_string(),
                updated_at: "2026-01-01T00:00:00Z".to_string(),
                deleted_at: None,
            })
            .await
            .expect("seed document");
    }

    fn asset(id: &str, document_id: &str, path: &str) -> DocumentAsset {
        DocumentAsset {
            id: id.to_string(),
            document_id: document_id.to_string(),
            relative_path: path.to_string(),
            mime_type: Some("image/png".to_string()),
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn creates_lists_and_counts_assets() {
        let pool = test_pool().await;
        seed_document(&pool, "doc-1").await;
        seed_document(&pool, "doc-2").await;
        let repo = DocumentAssetRepository::new(&pool);

        repo.create(&asset("asset-1", "doc-1", "attachments/a.png"))
            .await
            .expect("asset 1");
        repo.create(&asset("asset-2", "doc-2", "attachments/a.png"))
            .await
            .expect("asset 2");
        repo.create(&asset("asset-3", "doc-1", "attachments/b.png"))
            .await
            .expect("asset 3");

        let list = repo.list_by_document("doc-1").await.expect("list");
        assert_eq!(list.len(), 2);
        assert!(repo
            .exists_for_document("doc-1", "attachments/a.png")
            .await
            .expect("exists"));
        assert!(!repo
            .exists_for_document("doc-2", "attachments/b.png")
            .await
            .expect("not exists"));

        assert_eq!(
            repo.count_by_path("attachments/a.png")
                .await
                .expect("count"),
            2
        );
        assert_eq!(
            repo.count_by_path("attachments/b.png")
                .await
                .expect("count"),
            1
        );
    }

    #[tokio::test]
    async fn deletes_assets_for_one_document_only() {
        let pool = test_pool().await;
        seed_document(&pool, "doc-1").await;
        seed_document(&pool, "doc-2").await;
        let repo = DocumentAssetRepository::new(&pool);

        repo.create(&asset("asset-1", "doc-1", "attachments/a.png"))
            .await
            .expect("asset 1");
        repo.create(&asset("asset-2", "doc-2", "attachments/a.png"))
            .await
            .expect("asset 2");

        assert_eq!(repo.delete_by_document("doc-1").await.expect("delete"), 1);
        assert_eq!(
            repo.count_by_path("attachments/a.png")
                .await
                .expect("count"),
            1
        );
        assert_eq!(repo.list_by_document("doc-1").await.expect("list").len(), 0);
        assert_eq!(repo.list_by_document("doc-2").await.expect("list").len(), 1);
    }
}
