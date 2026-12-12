use sqlx::{SqliteConnection, SqlitePool};

use crate::domain::writer_sound::WriterSound;
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct WriterSoundRow {
    id: String,
    name: String,
    relative_path: String,
    hash: String,
    format: String,
    size_bytes: i64,
    created_at: String,
}

impl From<WriterSoundRow> for WriterSound {
    fn from(row: WriterSoundRow) -> Self {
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
 FROM writer_sounds";

pub struct WriterSoundRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> WriterSoundRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self) -> Result<Vec<WriterSound>, AppError> {
        let rows: Vec<WriterSoundRow> =
            sqlx::query_as(&format!("{SELECT_COLUMNS} ORDER BY created_at, id"))
                .fetch_all(self.pool)
                .await?;

        Ok(rows.into_iter().map(WriterSound::from).collect())
    }

    pub async fn get(&self, id: &str) -> Result<Option<WriterSound>, AppError> {
        let row: Option<WriterSoundRow> = sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE id = ?"))
            .bind(id)
            .fetch_optional(self.pool)
            .await?;

        Ok(row.map(WriterSound::from))
    }

    pub async fn get_by_hash(&self, hash: &str) -> Result<Option<WriterSound>, AppError> {
        let row: Option<WriterSoundRow> =
            sqlx::query_as(&format!("{SELECT_COLUMNS} WHERE hash = ?"))
                .bind(hash)
                .fetch_optional(self.pool)
                .await?;

        Ok(row.map(WriterSound::from))
    }

    pub async fn create_in(
        conn: &mut SqliteConnection,
        sound: &WriterSound,
    ) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO writer_sounds
             (id, name, relative_path, hash, format, size_bytes, created_at)
             VALUES (?, ?, ?, ?, ?, ?, ?)",
        )
        .bind(&sound.id)
        .bind(&sound.name)
        .bind(&sound.relative_path)
        .bind(&sound.hash)
        .bind(&sound.format)
        .bind(sound.size_bytes)
        .bind(&sound.created_at)
        .execute(&mut *conn)
        .await?;

        Ok(())
    }

    pub async fn rename_in(
        conn: &mut SqliteConnection,
        id: &str,
        name: &str,
    ) -> Result<bool, AppError> {
        let result = sqlx::query("UPDATE writer_sounds SET name = ? WHERE id = ?")
            .bind(name)
            .bind(id)
            .execute(&mut *conn)
            .await?;

        Ok(result.rows_affected() > 0)
    }

    pub async fn delete_in(conn: &mut SqliteConnection, id: &str) -> Result<bool, AppError> {
        let result = sqlx::query("DELETE FROM writer_sounds WHERE id = ?")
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

    fn sound(id: &str, hash: &str) -> WriterSound {
        WriterSound {
            id: id.to_string(),
            name: "示例音效".to_string(),
            relative_path: format!("sounds/{hash}.wav"),
            hash: hash.to_string(),
            format: "wav".to_string(),
            size_bytes: 1024,
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[tokio::test]
    async fn creates_lists_renames_and_deletes_sounds() {
        let pool = test_pool().await;
        let repo = WriterSoundRepository::new(&pool);
        let mut tx = pool.begin().await.expect("tx");
        WriterSoundRepository::create_in(&mut tx, &sound("sound-1", "hash-1"))
            .await
            .expect("sound 1");
        WriterSoundRepository::create_in(&mut tx, &sound("sound-2", "hash-2"))
            .await
            .expect("sound 2");
        tx.commit().await.expect("commit");

        assert_eq!(repo.list().await.expect("list").len(), 2);
        assert!(repo.get_by_hash("hash-1").await.expect("by hash").is_some());

        let mut tx = pool.begin().await.expect("tx");
        assert!(
            WriterSoundRepository::rename_in(&mut tx, "sound-1", "新名字")
                .await
                .expect("rename")
        );
        tx.commit().await.expect("commit");
        assert_eq!(
            repo.get("sound-1").await.expect("get").expect("sound").name,
            "新名字"
        );

        let mut tx = pool.begin().await.expect("tx");
        assert!(WriterSoundRepository::delete_in(&mut tx, "sound-2")
            .await
            .expect("delete"));
        tx.commit().await.expect("commit");
        assert!(repo.get("sound-2").await.expect("get").is_none());
    }
}
