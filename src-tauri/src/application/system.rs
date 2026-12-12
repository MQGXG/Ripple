use std::path::{Path, PathBuf};

use sqlx::SqlitePool;

use crate::application::books::BookService;
use crate::error::AppError;
use crate::infrastructure::filesystem::disk::{available_bytes, directory_size_bytes};
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::open;

#[derive(Debug)]
pub struct StorageSnapshot {
    pub data_root: PathBuf,
    pub system_root: PathBuf,
    pub database_path: PathBuf,
    pub database_size_bytes: u64,
    pub library_root: PathBuf,
    pub books_dir: PathBuf,
    pub books_size_bytes: u64,
    pub attachments_dir: PathBuf,
    pub attachments_size_bytes: u64,
    pub covers_dir: PathBuf,
    pub covers_size_bytes: u64,
    pub backgrounds_dir: PathBuf,
    pub backgrounds_size_bytes: u64,
    pub fonts_dir: PathBuf,
    pub fonts_size_bytes: u64,
    pub sounds_dir: PathBuf,
    pub sounds_size_bytes: u64,
    pub exports_dir: PathBuf,
    pub exports_size_bytes: u64,
    pub cache_dir: PathBuf,
    pub cache_size_bytes: u64,
    pub backups_dir: PathBuf,
    pub backups_size_bytes: u64,
    pub logs_dir: PathBuf,
    pub logs_size_bytes: u64,
    pub import_sessions_dir: PathBuf,
    pub import_sessions_size_bytes: u64,
    pub book_count: i64,
    pub library_disk_free_bytes: Option<u64>,
    pub system_disk_free_bytes: Option<u64>,
}

pub struct SystemService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
    db_path: &'a Path,
}

impl<'a> SystemService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout, db_path: &'a Path) -> Self {
        Self {
            pool,
            storage,
            db_path,
        }
    }

    pub async fn storage_snapshot(&self) -> Result<StorageSnapshot, AppError> {
        let book_count = BookService::new(self.pool).count().await?;
        let database_size_bytes = std::fs::metadata(self.db_path)
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        let fonts_dir = self.storage.library_dir.join("fonts");
        let sounds_dir = self.storage.library_dir.join("sounds");
        let import_sessions_dir = self.import_sessions_dir();

        Ok(StorageSnapshot {
            data_root: self.storage.root.clone(),
            system_root: self.storage.system_root.clone(),
            database_path: self.db_path.to_path_buf(),
            database_size_bytes,
            library_root: self.storage.library_dir.clone(),
            books_dir: self.storage.books_dir.clone(),
            books_size_bytes: directory_size_bytes(&self.storage.books_dir),
            attachments_dir: self.storage.attachments_dir.clone(),
            attachments_size_bytes: directory_size_bytes(&self.storage.attachments_dir),
            covers_dir: self.storage.covers_dir.clone(),
            covers_size_bytes: directory_size_bytes(&self.storage.covers_dir),
            backgrounds_dir: self.storage.backgrounds_dir.clone(),
            backgrounds_size_bytes: directory_size_bytes(&self.storage.backgrounds_dir),
            fonts_dir: fonts_dir.clone(),
            fonts_size_bytes: directory_size_bytes(&fonts_dir),
            sounds_dir: sounds_dir.clone(),
            sounds_size_bytes: directory_size_bytes(&sounds_dir),
            exports_dir: self.storage.exports_dir.clone(),
            exports_size_bytes: directory_size_bytes(&self.storage.exports_dir),
            cache_dir: self.storage.cache_dir.clone(),
            cache_size_bytes: directory_size_bytes(&self.storage.cache_dir),
            backups_dir: self.storage.backups_dir.clone(),
            backups_size_bytes: directory_size_bytes(&self.storage.backups_dir),
            logs_dir: self.storage.logs_dir.clone(),
            logs_size_bytes: directory_size_bytes(&self.storage.logs_dir),
            import_sessions_dir: import_sessions_dir.clone(),
            import_sessions_size_bytes: directory_size_bytes(&import_sessions_dir),
            book_count,
            library_disk_free_bytes: available_bytes(&self.storage.library_dir),
            system_disk_free_bytes: available_bytes(&self.storage.system_root),
        })
    }

    pub fn open_storage_location(&self, location: &str) -> Result<(), AppError> {
        let (path, reveal) = self.resolve_location(location)?;

        if reveal {
            open::reveal_file(&path)
        } else {
            open::open_directory(&path)
        }
    }

    pub(crate) fn resolve_location(&self, location: &str) -> Result<(PathBuf, bool), AppError> {
        let storage = self.storage;
        let path = match location.trim() {
            "data-root" => storage.root.clone(),
            "system-root" => storage.system_root.clone(),
            "database" => return Ok((self.db_path.to_path_buf(), true)),
            "library" => storage.library_dir.clone(),
            "books" => storage.books_dir.clone(),
            "attachments" => storage.attachments_dir.clone(),
            "covers" => storage.covers_dir.clone(),
            "backgrounds" => storage.backgrounds_dir.clone(),
            "fonts" => storage.library_dir.join("fonts"),
            "sounds" => storage.library_dir.join("sounds"),
            "exports" => storage.exports_dir.clone(),
            "cache" => storage.cache_dir.clone(),
            "backups" => storage.backups_dir.clone(),
            "logs" => storage.logs_dir.clone(),
            "import-sessions" => self.import_sessions_dir(),
            _ => {
                return Err(AppError::business(
                    "SYSTEM_STORAGE_LOCATION_INVALID",
                    "不支持的存储位置",
                ))
            }
        };

        Ok((path, false))
    }

    fn import_sessions_dir(&self) -> PathBuf {
        self.db_path
            .parent()
            .map(|path| path.join("import-sessions"))
            .unwrap_or_else(|| PathBuf::from("import-sessions"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;
    use uuid::Uuid;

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

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-system-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    #[tokio::test]
    async fn resolves_supported_storage_locations() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let db_path = layout.database_dir.join("app.sqlite");
        let service = SystemService::new(&pool, &layout, &db_path);

        assert_eq!(
            service.resolve_location("data-root").expect("root").0,
            layout.root
        );
        assert_eq!(
            service.resolve_location("system-root").expect("system").0,
            layout.system_root
        );
        assert_eq!(
            service.resolve_location("database").expect("database"),
            (db_path.clone(), true)
        );
        assert_eq!(
            service.resolve_location("library").expect("library").0,
            layout.library_dir
        );
        assert_eq!(
            service
                .resolve_location("backgrounds")
                .expect("backgrounds")
                .0,
            layout.backgrounds_dir
        );
        assert_eq!(
            service.resolve_location("fonts").expect("fonts").0,
            layout.library_dir.join("fonts")
        );
        assert_eq!(
            service.resolve_location("sounds").expect("sounds").0,
            layout.library_dir.join("sounds")
        );
        assert_eq!(
            service
                .resolve_location("import-sessions")
                .expect("sessions")
                .0,
            layout.database_dir.join("import-sessions")
        );

        let error = service
            .resolve_location("unknown")
            .expect_err("unknown location");
        assert_eq!(error.code(), "SYSTEM_STORAGE_LOCATION_INVALID");

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
