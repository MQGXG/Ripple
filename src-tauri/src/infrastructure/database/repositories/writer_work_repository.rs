use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::writer_work::{WriterWork, WriterWorkSummary};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct WriterWorkRow {
    id: String,
    title: String,
    author: Option<String>,
    description: Option<String>,
    cover_path: Option<String>,
    group_id: Option<String>,
    sort_order: i64,
    hidden_at: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
}

impl From<WriterWorkRow> for WriterWork {
    fn from(row: WriterWorkRow) -> Self {
        Self {
            id: row.id,
            title: row.title,
            author: row.author,
            description: row.description,
            cover_path: row.cover_path,
            group_id: row.group_id,
            sort_order: row.sort_order,
            hidden_at: row.hidden_at,
            created_at: row.created_at,
            updated_at: row.updated_at,
            deleted_at: row.deleted_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct WriterWorkSummaryRow {
    id: String,
    title: String,
    author: Option<String>,
    description: Option<String>,
    cover_path: Option<String>,
    group_id: Option<String>,
    sort_order: i64,
    hidden_at: Option<String>,
    created_at: String,
    updated_at: String,
    deleted_at: Option<String>,
    volume_count: i64,
    chapter_count: i64,
    word_count: i64,
}

impl From<WriterWorkSummaryRow> for WriterWorkSummary {
    fn from(row: WriterWorkSummaryRow) -> Self {
        Self {
            work: WriterWork {
                id: row.id,
                title: row.title,
                author: row.author,
                description: row.description,
                cover_path: row.cover_path,
                group_id: row.group_id,
                sort_order: row.sort_order,
                hidden_at: row.hidden_at,
                created_at: row.created_at,
                updated_at: row.updated_at,
                deleted_at: row.deleted_at,
            },
            volume_count: row.volume_count,
            chapter_count: row.chapter_count,
            word_count: row.word_count,
        }
    }
}

pub struct WriterWorkRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WriterWorkRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(
        &self,
        include_deleted: bool,
        include_hidden: bool,
    ) -> Result<Vec<WriterWorkSummary>, AppError> {
        let status = if include_deleted {
            "w.deleted_at IS NOT NULL"
        } else if include_hidden {
            "w.deleted_at IS NULL"
        } else {
            "w.deleted_at IS NULL AND w.hidden_at IS NULL"
        };

        let sql = format!(
            "SELECT w.id, w.title, w.author, w.description, w.cover_path,
                    w.group_id, w.order_index AS sort_order, w.hidden_at,
                    w.created_at, w.updated_at, w.deleted_at,
                    (SELECT COUNT(*) FROM document_folders f
                     WHERE f.work_id = w.id AND f.parent_id IS NULL) AS volume_count,
                    (SELECT COUNT(*) FROM documents d
                     WHERE d.work_id = w.id AND d.deleted_at IS NULL
                       AND d.outline_kind IS NULL) AS chapter_count,
                    (SELECT COALESCE(SUM(d.word_count), 0) FROM documents d
                     WHERE d.work_id = w.id AND d.deleted_at IS NULL
                       AND d.outline_kind IS NULL) AS word_count
             FROM writer_works w
             WHERE {status}
             ORDER BY w.order_index, w.created_at, w.id"
        );

        let rows: Vec<WriterWorkSummaryRow> = sqlx::query_as(&sql).fetch_all(self.pool).await?;
        Ok(rows.into_iter().map(WriterWorkSummary::from).collect())
    }

    /// 返回作品，包含已软删除的记录，供恢复和封面操作使用。
    pub async fn get(&self, id: &str) -> Result<Option<WriterWork>, AppError> {
        let row: Option<WriterWorkRow> = sqlx::query_as(
            "SELECT id, title, author, description, cover_path, group_id,
                    order_index AS sort_order, hidden_at, created_at, updated_at, deleted_at
             FROM writer_works WHERE id = ?",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(WriterWork::from))
    }

    pub async fn get_active(&self, id: &str) -> Result<Option<WriterWork>, AppError> {
        Ok(self.get(id).await?.filter(|work| work.deleted_at.is_none()))
    }

    pub async fn get_summary(&self, id: &str) -> Result<Option<WriterWorkSummary>, AppError> {
        let row: Option<WriterWorkSummaryRow> = sqlx::query_as(
            "SELECT w.id, w.title, w.author, w.description, w.cover_path,
                    w.group_id, w.order_index AS sort_order, w.hidden_at,
                    w.created_at, w.updated_at, w.deleted_at,
                    (SELECT COUNT(*) FROM document_folders f
                     WHERE f.work_id = w.id AND f.parent_id IS NULL) AS volume_count,
                    (SELECT COUNT(*) FROM documents d
                     WHERE d.work_id = w.id AND d.deleted_at IS NULL
                       AND d.outline_kind IS NULL) AS chapter_count,
                    (SELECT COALESCE(SUM(d.word_count), 0) FROM documents d
                     WHERE d.work_id = w.id AND d.deleted_at IS NULL
                       AND d.outline_kind IS NULL) AS word_count
             FROM writer_works w
             WHERE w.id = ?",
        )
        .bind(id)
        .fetch_optional(self.pool)
        .await?;

        Ok(row.map(WriterWorkSummary::from))
    }

    pub async fn next_sort_order(&self) -> Result<i64, AppError> {
        let (next,): (i64,) = sqlx::query_as(
            "SELECT COALESCE(MAX(order_index), -1) + 1 FROM (
                 SELECT order_index FROM writer_works
                 UNION ALL
                 SELECT order_index FROM writer_work_groups
             )",
        )
        .fetch_one(self.pool)
        .await?;

        Ok(next)
    }

    /// 事务内计算作品排序，避免导入时与其它写入并发拿到同一个序号。
    pub async fn next_sort_order_in(conn: &mut SqliteConnection) -> Result<i64, AppError> {
        let (next,): (i64,) = sqlx::query_as(
            "SELECT COALESCE(MAX(order_index), -1) + 1 FROM (
                 SELECT order_index FROM writer_works
                 UNION ALL
                 SELECT order_index FROM writer_work_groups
             )",
        )
        .fetch_one(&mut *conn)
        .await?;

        Ok(next)
    }

    pub async fn create_in(conn: &mut SqliteConnection, work: &WriterWork) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO writer_works
             (id, title, author, description, cover_path, group_id, order_index,
              hidden_at, created_at, updated_at, deleted_at)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&work.id)
        .bind(&work.title)
        .bind(&work.author)
        .bind(&work.description)
        .bind(&work.cover_path)
        .bind(&work.group_id)
        .bind(work.sort_order)
        .bind(&work.hidden_at)
        .bind(&work.created_at)
        .bind(&work.updated_at)
        .bind(&work.deleted_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn update_meta_in(
        conn: &mut SqliteConnection,
        id: &str,
        title: &str,
        author: Option<&str>,
        description: Option<&str>,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_works
             SET title = ?, author = ?, description = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(title)
        .bind(author)
        .bind(description)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    /// 仅更新作品的最近更新时间；用于追加章节后刷新码字台排序。
    pub async fn touch_in(
        conn: &mut SqliteConnection,
        id: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_works SET updated_at = ? WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn set_cover_in(
        conn: &mut SqliteConnection,
        id: &str,
        cover_path: Option<&str>,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_works
             SET cover_path = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(cover_path)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn set_hidden_in(
        conn: &mut SqliteConnection,
        id: &str,
        hidden_at: Option<&str>,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_works
             SET hidden_at = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(hidden_at)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn set_group_in(
        conn: &mut SqliteConnection,
        id: &str,
        group_id: Option<&str>,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_works
             SET group_id = ?, updated_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(group_id)
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn soft_delete_in(
        conn: &mut SqliteConnection,
        id: &str,
        deleted_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_works SET deleted_at = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(deleted_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn restore_in(
        conn: &mut SqliteConnection,
        id: &str,
        updated_at: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_works
             SET deleted_at = NULL, hidden_at = NULL, updated_at = ?
             WHERE id = ? AND deleted_at IS NOT NULL",
        )
        .bind(updated_at)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn hard_delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result =
            sqlx::query("DELETE FROM writer_works WHERE id = ? AND deleted_at IS NOT NULL")
                .bind(id)
                .execute(&mut *conn)
                .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn set_order_in(
        conn: &mut SqliteConnection,
        id: &str,
        order_index: i64,
    ) -> Result<bool, AppError> {
        let result = sqlx::query(
            "UPDATE writer_works SET order_index = ?
             WHERE id = ? AND deleted_at IS NULL",
        )
        .bind(order_index)
        .bind(id)
        .execute(&mut *conn)
        .await?;

        Ok(result.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::document::{Document, EMPTY_DOCUMENT_JSON};
    use crate::infrastructure::database::repositories::document_folder_repository::DocumentFolderRepository;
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

    fn work(id: &str, title: &str) -> WriterWork {
        WriterWork {
            id: id.to_string(),
            title: title.to_string(),
            author: Some("作者".to_string()),
            description: None,
            cover_path: None,
            group_id: None,
            sort_order: 0,
            hidden_at: None,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            deleted_at: None,
        }
    }

    fn document(id: &str, work_id: &str, folder_id: Option<&str>, words: i64) -> Document {
        Document {
            id: id.to_string(),
            work_id: Some(work_id.to_string()),
            folder_id: folder_id.map(str::to_string),
            title: id.to_string(),
            content_json: EMPTY_DOCUMENT_JSON.to_string(),
            content_text: String::new(),
            word_count: words,
            revision: 0,
            sort_order: 0,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
            deleted_at: None,
        }
    }

    #[tokio::test]
    async fn lists_works_with_volume_chapter_and_word_stats() {
        let pool = test_pool().await;
        let repo = WriterWorkRepository::new(&pool);
        let mut tx = pool.begin().await.expect("tx");
        WriterWorkRepository::create_in(&mut tx, &work("work-1", "长篇"))
            .await
            .expect("work 1");
        WriterWorkRepository::create_in(&mut tx, &work("work-2", "短篇"))
            .await
            .expect("work 2");
        tx.commit().await.expect("commit");

        let folder = crate::domain::document::DocumentFolder {
            id: "folder-1".to_string(),
            work_id: Some("work-1".to_string()),
            parent_id: None,
            name: "第一卷".to_string(),
            sort_order: 0,
            created_at: "2026-01-01T00:00:00Z".to_string(),
            updated_at: "2026-01-01T00:00:00Z".to_string(),
        };
        DocumentFolderRepository::new(&pool)
            .create(&folder)
            .await
            .expect("folder");
        DocumentRepository::new(&pool)
            .create(&document("doc-1", "work-1", Some("folder-1"), 120))
            .await
            .expect("doc 1");
        DocumentRepository::new(&pool)
            .create(&document("doc-2", "work-1", None, 80))
            .await
            .expect("doc 2");
        DocumentRepository::new(&pool)
            .create(&document("doc-3", "work-2", None, 10))
            .await
            .expect("doc 3");

        let works = repo.list(false, false).await.expect("list");
        assert_eq!(works.len(), 2);
        let long = works.iter().find(|item| item.work.id == "work-1").unwrap();
        assert_eq!(long.volume_count, 1);
        assert_eq!(long.chapter_count, 2);
        assert_eq!(long.word_count, 200);
        let short = works.iter().find(|item| item.work.id == "work-2").unwrap();
        assert_eq!(short.volume_count, 0);
        assert_eq!(short.chapter_count, 1);
        assert_eq!(short.word_count, 10);
    }

    #[tokio::test]
    async fn soft_deletes_restores_and_updates_meta() {
        let pool = test_pool().await;
        let repo = WriterWorkRepository::new(&pool);
        let mut tx = pool.begin().await.expect("tx");
        WriterWorkRepository::create_in(&mut tx, &work("work-1", "旧标题"))
            .await
            .expect("work");
        tx.commit().await.expect("commit");

        let mut tx = pool.begin().await.expect("tx");
        assert!(WriterWorkRepository::update_meta_in(
            &mut tx,
            "work-1",
            "新标题",
            Some("新作者"),
            Some("简介"),
            "2026-02-01T00:00:00Z",
        )
        .await
        .expect("update"));
        tx.commit().await.expect("commit");

        let updated = repo.get("work-1").await.expect("get").expect("work");
        assert_eq!(updated.title, "新标题");
        assert_eq!(updated.author.as_deref(), Some("新作者"));

        let mut tx = pool.begin().await.expect("tx");
        assert!(
            WriterWorkRepository::soft_delete_in(&mut tx, "work-1", "2026-03-01T00:00:00Z",)
                .await
                .expect("delete")
        );
        tx.commit().await.expect("commit");
        assert!(repo.get_active("work-1").await.expect("active").is_none());
        assert_eq!(repo.list(false, false).await.expect("active list").len(), 0);
        assert_eq!(repo.list(true, false).await.expect("deleted list").len(), 1);

        let mut tx = pool.begin().await.expect("tx");
        assert!(
            WriterWorkRepository::restore_in(&mut tx, "work-1", "2026-03-02T00:00:00Z")
                .await
                .expect("restore")
        );
        tx.commit().await.expect("commit");
        assert!(repo.get_active("work-1").await.expect("active").is_some());
    }
}
