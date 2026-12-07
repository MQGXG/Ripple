use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::writer_font::WriterFont;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct WriterFontRow {
    id: String,
    name: String,
    relative_path: String,
    hash: String,
    format: String,
    size_bytes: i64,
    created_at: String,
}

impl From<WriterFontRow> for WriterFont {
    fn from(row: WriterFontRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            relative_path: row.relative_path,
            hash: row.hash,
            format: row.format,
            size_bytes: row.size_bytes,
            created_at: row.created_at,
        }
    }
}

const SELECT_COLUMNS: &str = "SELECT id, name, relative_path, hash, format, size_bytes, created_at
 FROM writer_fonts";

pub struct WriterFontRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WriterFontRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self) -> Result<Vec<WriterFont>, AppError> {
        let rows: Vec<WriterFontRow> =
            sqlx::query_as(&format!("{SELECT_COLUMNS} ORDER BY created_at, id"))
                .fetch_all(self.pool)
                .await?;

        Ok(rows.into_iter().map(WriterFont::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<WriterFont>, AppError> {
        let row: Option<WriterFontRow> = sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE id = ?"))
            .bind(id)
            .fetch_optional(self.pool)
            .await?;

        Ok(row.map(WriterFont::from))
    }

    pub async fn get_by_hash(&self, hash: &str) -> Result<Option<WriterFont>, AppError> {
        let row: Option<WriterFontRow> =
            sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE hash = ?"))
                .bind(hash)
                .fetch_optional(self.pool)
                .await?;

        Ok(row.map(WriterFont::from))
    }

    pub async fn count(&self) -> Result<i64, AppError> {
        let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM writer_fonts")
            .fetch_one(self.pool)
            .await?;
        Ok(count)
    }

    pub async fn create_in(conn: &mut SqliteConnection, font: &WriterFont) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO writer_fonts
             (id, name, relative_path, hash, format, size_bytes, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&font.id)
        .bind(&font.name)
        .bind(&font.relative_path)
        .bind(&font.hash)
        .bind(&font.format)
        .bind(font.size_bytes)
        .bind(&font.created_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn rename_in(
        conn: &mut SqliteConnection,
        id: &str,
        name: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query("UPDATE writer_fonts SET name = ? WHERE id = ?")
            .bind(name)
            .bind(id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM writer_fonts WHERE id = ?")
            .bind(id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected() > 0)
    }
}

#[cfg(test)]
mod tests {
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

    fn font(id: &str, hash: &str) -> WriterFont {
        WriterFont {
            id: id.to_string(),
            name: "示例字体".to_string(),
            relative_path: format!("fonts/{hash}.ttf"),
            hash: hash.to_string(),
            format: "ttf".to_string(),
            size_bytes: 1024,
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn creates_lists_and_deletes_fonts() {
        let pool = test_pool().await;
        let repo = WriterFontRepository::new(&pool);
        let mut tx = pool.begin().await.expect("tx");
        WriterFontRepository::create_in(&mut tx, &font("font-1", "hash-1"))
            .await
            .expect("font 1");
        WriterFontRepository::create_in(&mut tx, &font("font-2", "hash-2"))
            .await
            .expect("font 2");
        tx.commit().await.expect("commit");

        assert_eq!(repo.list().await.expect("list").len(), 2);
        assert_eq!(repo.count().await.expect("count"), 2);
        assert!(repo.get_by_hash("hash-1").await.expect("by hash").is_some());

        let mut tx = pool.begin().await.expect("tx");
        assert!(WriterFontRepository::rename_in(&mut tx, "font-1", "新名字")
            .await
            .expect("rename"));
        tx.commit().await.expect("commit");
        assert_eq!(
            repo.get("font-1").await.expect("get").expect("font").name,
            "新名字"
        );

        let mut tx = pool.begin().await.expect("tx");
        assert!(WriterFontRepository::delete_in(&mut tx, "font-2")
            .await
            .expect("delete"));
        tx.commit().await.expect("commit");
        assert!(repo.get("font-2").await.expect("get").is_none());
    }
}
