use sqlx::SqlitePool;

use crate::domain::book::BookChapter;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct BookChapterRow {
    id: String,
    book_id: String,
    parent_id: Option<String>,
    title: String,
    href: Option<String>,
    order_index: i64,
}

impl From<BookChapterRow> for BookChapter {
    fn from(row: BookChapterRow) -> Self {
        Self {
            id: row.id,
            book_id: row.book_id,
            parent_id: row.parent_id,
            title: row.title,
            href: row.href,
            order_index: row.order_index,
        }
    }
}

pub struct BookChapterRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> BookChapterRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_by_book(&self, book_id: &str) -> Result<Vec<BookChapter>, AppError> {
        let rows: Vec<BookChapterRow> = sqlx::query_as(
            "SELECT id, book_id, parent_id, title, href, order_index
             FROM book_chapters
             WHERE book_id = ?
             ORDER BY order_index ASC, id ASC",
        )
        .bind(book_id)
        .fetch_all(self.pool)
        .await?;

        Ok(rows.into_iter().map(BookChapter::from).collect())
    }

    /// 重新导入或重建目录时先清空旧章节。
    #[allow(dead_code)]
    pub async fn delete_by_book(&self, book_id: &str) -> Result<u64, AppError> {
        let result = sqlx::query("DELETE FROM book_chapters WHERE book_id = ?")
            .bind(book_id)
            .execute(self.pool)
            .await?;

        Ok(result.rows_affected())
    }

    /// 批量写入章节，父节点需先于子节点出现，整个过程在单事务内完成。
    /// M2 的导入编排会调用；当前仅由仓储测试覆盖。
    #[allow(dead_code)]
    pub async fn create_many(&self, chapters: &[BookChapter]) -> Result<(), AppError> {
        let mut transaction = self.pool.begin().await?;

        for chapter in chapters {
            sqlx::query(
                "INSERT INTO book_chapters
                 (id, book_id, parent_id, title, href, order_index)
                 VALUES (?, ?, ?, ?, ?, ?)",
            )
            .bind(&chapter.id)
            .bind(&chapter.book_id)
            .bind(&chapter.parent_id)
            .bind(&chapter.title)
            .bind(&chapter.href)
            .bind(chapter.order_index)
            .execute(&mut *transaction)
            .await?;
        }

        transaction.commit().await?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::book::Book;
    use crate::infrastructure::database::repositories::book_repository::BookRepository;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memory database should open");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations should run");

        pool
    }

    async fn seed_book(pool: &SqlitePool) {
        BookRepository::new(pool)
            .create(&Book {
                id: "book-1".to_string(),
                title: "观澜".to_string(),
                subtitle: None,
                authors_json: "[]".to_string(),
                publisher: None,
                published_at: None,
                language: None,
                description: None,
                cover_path: None,
                source_format: "epub".to_string(),
                is_favorite: false,
                group_id: None,
                created_at: "2026-01-01T00:00:00Z".to_string(),
                updated_at: "2026-01-01T00:00:00Z".to_string(),
                deleted_at: None,
            })
            .await
            .expect("seed book");
    }

    fn chapter(id: &str, parent_id: Option<&str>, title: &str, order_index: i64) -> BookChapter {
        BookChapter {
            id: id.to_string(),
            book_id: "book-1".to_string(),
            parent_id: parent_id.map(str::to_string),
            title: title.to_string(),
            href: Some(format!("Text/{id}.xhtml")),
            order_index,
        }
    }

    #[tokio::test]
    async fn creates_and_lists_chapters_in_order_with_hierarchy() {
        let pool = test_pool().await;
        seed_book(&pool).await;

        let repo = BookChapterRepository::new(&pool);
        repo.create_many(&[
            chapter("ch-1", None, "第一章", 0),
            chapter("ch-2", Some("ch-1"), "第一节", 1),
            chapter("ch-3", None, "第二章", 2),
        ])
        .await
        .expect("create chapters");

        let chapters = repo.list_by_book("book-1").await.expect("list");
        assert_eq!(chapters.len(), 3);
        assert_eq!(chapters[0].title, "第一章");
        assert_eq!(chapters[1].parent_id.as_deref(), Some("ch-1"));
        assert_eq!(chapters[2].order_index, 2);
    }

    #[tokio::test]
    async fn deleting_by_book_removes_all_chapters() {
        let pool = test_pool().await;
        seed_book(&pool).await;

        let repo = BookChapterRepository::new(&pool);
        repo.create_many(&[chapter("ch-1", None, "第一章", 0)])
            .await
            .expect("create chapters");

        assert_eq!(repo.delete_by_book("book-1").await.expect("delete"), 1);
        assert!(repo.list_by_book("book-1").await.expect("list").is_empty());
    }
}
