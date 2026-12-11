use std::path::PathBuf;

use sqlx::SqlitePool;

use crate::application::tasks::registry::TaskRegistry;
use crate::application::writer_import_session::ImportSessionStore;
use crate::infrastructure::filesystem::layout::StorageLayout;

pub struct AppState {
    pub pool: SqlitePool,
    pub db_path: PathBuf,
    pub storage: StorageLayout,
    pub tasks: TaskRegistry,
    pub import_sessions: ImportSessionStore,
}

impl AppState {
    pub fn new(pool: SqlitePool, db_path: PathBuf, storage: StorageLayout) -> Self {
        let sessions_root = db_path
            .parent()
            .map(|path| path.join("import-sessions"))
            .unwrap_or_else(|| PathBuf::from("import-sessions"));
        Self {
            pool,
            db_path,
            storage,
            tasks: TaskRegistry::default(),
            import_sessions: ImportSessionStore::new(sessions_root),
        }
    }
}
