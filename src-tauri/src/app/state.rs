use std::path::PathBuf;

use sqlx::SqlitePool;

use crate::application::tasks::registry::TaskRegistry;
use crate::infrastructure::filesystem::layout::StorageLayout;

pub struct AppState {
    pub pool: SqlitePool,
    pub db_path: PathBuf,
    pub storage: StorageLayout,
    pub tasks: TaskRegistry,
}

impl AppState {
    pub fn new(pool: SqlitePool, db_path: PathBuf, storage: StorageLayout) -> Self {
        Self {
            pool,
            db_path,
            storage,
            tasks: TaskRegistry::default(),
        }
    }
}
