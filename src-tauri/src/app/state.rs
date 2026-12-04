use std::path::PathBuf;

use sqlx::SqlitePool;

pub struct AppState {
    pub pool: SqlitePool,
    pub db_path: PathBuf,
}

impl AppState {
    pub fn new(pool: SqlitePool, db_path: PathBuf) -> Self {
        Self { pool, db_path }
    }
}
