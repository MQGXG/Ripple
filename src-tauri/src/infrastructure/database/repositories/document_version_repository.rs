use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::document::{DocumentVersion, DocumentVersionSummary};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct DocumentVersionRow {
    id: String,
    document_id: String,
    version_number: i64,
    content_json: String,
    content_text: String,
    change_summary: Option<String>,
    created_at: String,
}

impl From<DocumentVersionRow> for DocumentVersion {
    fn from(row: DocumentVersionRow) -> Self {
        Self {
            id: row.id,
            document_id: row.document_id,
            version_number: row.version_number,
            content_json: row.content_json,
            content_text: row.content_text,
            change_summary: row.change_summary,
            created_at: row.created_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct DocumentVersionSummaryRow {
    id: String,
    document_id: String,
    version_number: i64,
    is_auto: i64,
    change_summary: Option<String>,
    preview: String,
    created_at: String,
}

impl From<DocumentVersionSummaryRow> for DocumentVersionSummary {
    fn from(row: DocumentVersionSummaryRow) -> Self {
        Self {
            id: row.id,
            document_id: row.document_id,
            version_number: row.version_number,
            is_auto: row.is_auto == 1,
            change_summary: row.change_summary,
            preview: row.preview,
            created_at: row.created_at,
        }
    }
}

/// 版本占用统计行；字节按 content_json/content_text 的文本长度估算。
#[derive(sqlx::FromRow, Default)]
pub struct DocumentVersionStatsRow {
    pub total_count: i64,
    pub total_bytes: i64,
    pub auto_count: i64,
    pub manual_count: i64,
    pub oldest_at: Option<String>,
    pub newest_at: Option<String>,
}

const SUMMARY_COLUMNS: &str = "SELECT id, document_id, version_number,
        CASE WHEN change_summary IS NULL THEN 1 ELSE 0 END AS is_auto,
        change_summary, substr(content_text, 1, 200) AS preview, created_at
 FROM document_versions";

pub struct DocumentVersionRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> DocumentVersionRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    /// 统计全部版本或指定文档的版本数量与字节占用。
    pub async fn stats(
        &self,
        document_id: Option<&str>,
    ) -> Result<DocumentVersionStatsRow, AppError> {
        let mut sql = String::from(
            "SELECT COUNT(*) AS total_count,
                    COALESCE(SUM(LENGTH(content_json) + LENGTH(content_text)), 0) AS total_bytes,
                    COALESCE(SUM(CASE WHEN change_summary IS NULL THEN 1 ELSE 0 END), 0) AS auto_count,
                    COALESCE(SUM(CASE WHEN change_summary IS NOT NULL THEN 1 ELSE 0 END), 0) AS manual_count,
                    MIN(created_at) AS oldest_at,
                    MAX(created_at) AS newest_at
             FROM document_versions",
        );

        if document_id.is_some() {
            sql.push_str(" WHERE document_id = ?");
        }

        let mut query = sqlx::query_as::<_, DocumentVersionStatsRow>(&sql);
        if let Some(id) = document_id {
            query = query.bind(id);
        }

        Ok(query.fetch_one(self.pool).await?)
    }

    pub async fn list(
        &self,
        document_id: &str,
        limit: i64,
    ) -> Result<Vec<DocumentVersionSummary>, AppError> {
        let rows: Vec<DocumentVersionSummaryRow> = sqlx::query_as(&format!(
            "{SUMMARY_COLUMNS} WHERE document_id = ?
             ORDER BY version_number DESC LIMIT ?"
        ))
        .bind(document_id)
        .bind(limit)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(DocumentVersionSummary::from).collect())
    }

    pub async fn get(&self, version_id: &str) -> Result<Option<DocumentVersion>, AppError> {
        let row: Option<DocumentVersionRow> = sqlx::query_as(
            "SELECT id, document_id, version_number, content_json, content_text,
                    change_summary, created_at
             FROM document_versions WHERE id = ?",
        )
        .bind(version_id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(DocumentVersion::from))
    }

    pub async fn get_summary(
        &self,
        version_id: &str,
    ) -> Result<Option<DocumentVersionSummary>, AppError> {
        let row: Option<DocumentVersionSummaryRow> =
            sqlx::query_as(&format!("{SUMMARY_COLUMNS} WHERE id = ?"))
                .bind(version_id)
                .fetch_optional(self.pool)
                .await?;

        Ok(row.map(DocumentVersionSummary::from))
    }

    pub async fn latest_version(
        &self,
        document_id: &str,
    ) -> Result<Option<DocumentVersion>, AppError> {
        let row: Option<DocumentVersionRow> = sqlx::query_as(
            "SELECT id, document_id, version_number, content_json, content_text,
                    change_summary, created_at
             FROM document_versions WHERE document_id = ?
             ORDER BY version_number DESC LIMIT 1",
        )
        .bind(document_id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(DocumentVersion::from))
    }

    pub async fn latest_auto_created_at(
        &self,
        document_id: &str,
    ) -> Result<Option<String>, AppError> {
        let row: Option<(String,)> = sqlx::query_as(
            "SELECT created_at FROM document_versions
             WHERE document_id = ? AND change_summary IS NULL
             ORDER BY version_number DESC LIMIT 1",
        )
        .bind(document_id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(|(created_at,)| created_at))
    }

    #[cfg(test)]
    pub async fn next_version_number(&self, document_id: &str) -> Result<i64, AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::next_version_number_in(&mut conn, document_id).await
    }

    pub async fn next_version_number_in(
        conn: &mut SqliteConnection,
        document_id: &str,
    ) -> Result<i64, AppError> {
        let (next,): (i64,) = sqlx::query_as(
            "SELECT COALESCE(MAX(version_number), 0) + 1
             FROM document_versions WHERE document_id = ?",
        )
        .bind(document_id)
        .fetch_one(&mut *conn)
        .await?;

        Ok(next)
    }

    #[cfg(test)]
    pub async fn create(&self, version: &DocumentVersion) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::create_in(&mut conn, version).await
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        version: &DocumentVersion,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO document_versions
             (id, document_id, version_number, content_json, content_text,
              change_summary, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&version.id)
        .bind(&version.document_id)
        .bind(version.version_number)
        .bind(&version.content_json)
        .bind(&version.content_text)
        .bind(&version.change_summary)
        .bind(&version.created_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    #[cfg(test)]
    pub async fn prune(
        &self,
        document_id: &str,
        auto_limit: i64,
        manual_limit: i64,
    ) -> Result<(), AppError> {
        let mut conn = self.pool.acquire().await?;
        Self::prune_in(&mut conn, document_id, auto_limit, manual_limit).await
    }

    pub async fn delete_by_document_in(
        conn: &mut SqliteConnection,
        document_id: &str,
    ) -> Result<u64, AppError> {
        let result = sqlx::query("DELETE FROM document_versions WHERE document_id = ?")
            .bind(document_id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected())
    }

    /// 清理自动版本：只删除非最新版本，手动/恢复版本不受影响。
    /// 返回 (删除数量, 释放字节估算)。
    pub async fn cleanup_auto_in(
        conn: &mut SqliteConnection,
        document_id: Option<&str>,
        cutoff: Option<&str>,
    ) -> Result<(u64, i64), AppError> {
        let mut conditions = String::from(
            "v.change_summary IS NULL AND EXISTS (
                SELECT 1 FROM document_versions newer
                WHERE newer.document_id = v.document_id
                  AND newer.version_number > v.version_number
            )",
        );
        let mut binds: Vec<&str> = Vec::new();

        if let Some(id) = document_id {
            conditions.push_str(" AND v.document_id = ?");
            binds.push(id);
        }

        if let Some(cutoff) = cutoff {
            conditions.push_str(" AND v.created_at < ?");
            binds.push(cutoff);
        }

        let sum_sql = format!(
            "SELECT COALESCE(SUM(LENGTH(v.content_json) + LENGTH(v.content_text)), 0)
             FROM document_versions v WHERE {conditions}"
        );
        let mut sum_query = sqlx::query_scalar::<_, i64>(&sum_sql);
        for bind in &binds {
            sum_query = sum_query.bind(*bind);
        }
        let freed_bytes = sum_query.fetch_one(&mut *conn).await?;

        let delete_sql = format!(
            "DELETE FROM document_versions WHERE id IN (
                SELECT v.id FROM document_versions v WHERE {conditions}
            )"
        );
        let mut delete_query = sqlx::query(&delete_sql);
        for bind in &binds {
            delete_query = delete_query.bind(*bind);
        }
        let removed = delete_query.execute(&mut *conn).await?.rows_affected();

        Ok((removed, freed_bytes))
    }

    /// 自动版本保留 `auto_limit` 个；非自动版本合计保留 `manual_limit` 个。
    pub async fn prune_in(
        conn: &mut SqliteConnection,
        document_id: &str,
        auto_limit: i64,
        manual_limit: i64,
    ) -> Result<(), AppError> {
        sqlx::query(
            "DELETE FROM document_versions
             WHERE document_id = ? AND change_summary IS NULL
               AND version_number NOT IN (
                   SELECT version_number FROM document_versions
                   WHERE document_id = ? AND change_summary IS NULL
                   ORDER BY version_number DESC LIMIT ?
               )",
        )
        .bind(document_id)
        .bind(document_id)
        .bind(auto_limit)
        .execute(&mut *conn)
        .await?;

        sqlx::query(
            "DELETE FROM document_versions
             WHERE document_id = ? AND change_summary IS NOT NULL
               AND version_number NOT IN (
                   SELECT version_number FROM document_versions
                   WHERE document_id = ? AND change_summary IS NOT NULL
                   ORDER BY version_number DESC LIMIT ?
               )",
        )
        .bind(document_id)
        .bind(document_id)
        .bind(manual_limit)
        .execute(&mut *conn)
        .await?;

        Ok(())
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

    async fn seed_document(pool: &SqlitePool) {
        DocumentRepository::new(pool)
            .create(&Document {
                id: "doc-1".to_string(),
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

    fn version(number: i64, summary: Option<&str>) -> DocumentVersion {
        DocumentVersion {
            id: format!("version-{number}"),
            document_id: "doc-1".to_string(),
            version_number: number,
            content_json: EMPTY_DOCUMENT_JSON.to_string(),
            content_text: format!("内容 {number}"),
            change_summary: summary.map(str::to_string),
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn creates_lists_and_reads_versions() {
        let pool = test_pool().await;
        seed_document(&pool).await;
        let repo = DocumentVersionRepository::new(&pool);

        assert_eq!(repo.next_version_number("doc-1").await.expect("next"), 1);
        repo.create(&version(1, Some("初始版本")))
            .await
            .expect("version 1");
        assert_eq!(repo.next_version_number("doc-1").await.expect("next"), 2);
        repo.create(&version(2, None)).await.expect("version 2");

        let list = repo.list("doc-1", 10).await.expect("list");
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].version_number, 2);
        assert!(list[0].is_auto);
        assert_eq!(list[1].change_summary.as_deref(), Some("初始版本"));
        assert_eq!(list[0].preview, "内容 2");

        let latest = repo
            .latest_version("doc-1")
            .await
            .expect("latest")
            .expect("version");
        assert_eq!(latest.version_number, 2);
        assert!(repo
            .latest_auto_created_at("doc-1")
            .await
            .expect("auto")
            .is_some());

        let full = repo.get("version-1").await.expect("get").expect("version");
        assert_eq!(full.content_text, "内容 1");
    }

    #[tokio::test]
    async fn prunes_auto_and_manual_versions_separately() {
        let pool = test_pool().await;
        seed_document(&pool).await;
        let repo = DocumentVersionRepository::new(&pool);

        for number in 1..=25 {
            repo.create(&version(number, None)).await.expect("auto");
        }
        for number in 26..=80 {
            repo.create(&version(number, Some("手动快照")))
                .await
                .expect("manual");
        }

        repo.prune("doc-1", 20, 50).await.expect("prune");

        let list = repo.list("doc-1", 200).await.expect("list");
        assert_eq!(list.len(), 70);
        assert_eq!(
            list.iter().filter(|item| item.is_auto).count(),
            20,
            "auto versions"
        );
        assert_eq!(
            list.iter().filter(|item| !item.is_auto).count(),
            50,
            "manual versions"
        );
        assert_eq!(list[0].version_number, 80);
        assert_eq!(list[69].version_number, 6);
    }
}
