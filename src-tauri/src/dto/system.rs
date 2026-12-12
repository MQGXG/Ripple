use serde::{Deserialize, Serialize};

use crate::application::storage_migration::LibraryMigrationSummary;
use crate::application::system::StorageSnapshot;
use crate::application::system_migration::SystemMigrationSummary;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfoDto {
    pub data_root: String,
    pub system_root: String,
    pub database_path: String,
    pub database_size_bytes: u64,
    pub library_root: String,
    pub books_dir: String,
    pub books_size_bytes: u64,
    pub attachments_dir: String,
    pub attachments_size_bytes: u64,
    pub covers_dir: String,
    pub covers_size_bytes: u64,
    pub backgrounds_dir: String,
    pub backgrounds_size_bytes: u64,
    pub fonts_dir: String,
    pub fonts_size_bytes: u64,
    pub sounds_dir: String,
    pub sounds_size_bytes: u64,
    pub exports_dir: String,
    pub exports_size_bytes: u64,
    pub cache_dir: String,
    pub cache_size_bytes: u64,
    pub backups_dir: String,
    pub backups_size_bytes: u64,
    pub logs_dir: String,
    pub logs_size_bytes: u64,
    pub import_sessions_dir: String,
    pub import_sessions_size_bytes: u64,
    pub book_count: i64,
    pub library_disk_free_bytes: Option<u64>,
    pub system_disk_free_bytes: Option<u64>,
}

impl From<StorageSnapshot> for StorageInfoDto {
    fn from(snapshot: StorageSnapshot) -> Self {
        let path = |value: std::path::PathBuf| value.to_string_lossy().into_owned();

        Self {
            data_root: path(snapshot.data_root),
            system_root: path(snapshot.system_root),
            database_path: path(snapshot.database_path),
            database_size_bytes: snapshot.database_size_bytes,
            library_root: path(snapshot.library_root),
            books_dir: path(snapshot.books_dir),
            books_size_bytes: snapshot.books_size_bytes,
            attachments_dir: path(snapshot.attachments_dir),
            attachments_size_bytes: snapshot.attachments_size_bytes,
            covers_dir: path(snapshot.covers_dir),
            covers_size_bytes: snapshot.covers_size_bytes,
            backgrounds_dir: path(snapshot.backgrounds_dir),
            backgrounds_size_bytes: snapshot.backgrounds_size_bytes,
            fonts_dir: path(snapshot.fonts_dir),
            fonts_size_bytes: snapshot.fonts_size_bytes,
            sounds_dir: path(snapshot.sounds_dir),
            sounds_size_bytes: snapshot.sounds_size_bytes,
            exports_dir: path(snapshot.exports_dir),
            exports_size_bytes: snapshot.exports_size_bytes,
            cache_dir: path(snapshot.cache_dir),
            cache_size_bytes: snapshot.cache_size_bytes,
            backups_dir: path(snapshot.backups_dir),
            backups_size_bytes: snapshot.backups_size_bytes,
            logs_dir: path(snapshot.logs_dir),
            logs_size_bytes: snapshot.logs_size_bytes,
            import_sessions_dir: path(snapshot.import_sessions_dir),
            import_sessions_size_bytes: snapshot.import_sessions_size_bytes,
            book_count: snapshot.book_count,
            library_disk_free_bytes: snapshot.library_disk_free_bytes,
            system_disk_free_bytes: snapshot.system_disk_free_bytes,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryMigrationDto {
    pub target_path: String,
    pub files: usize,
    pub bytes: u64,
    pub requires_restart: bool,
    pub source_removal_scheduled: bool,
}

impl From<LibraryMigrationSummary> for LibraryMigrationDto {
    fn from(summary: LibraryMigrationSummary) -> Self {
        Self {
            target_path: summary.target.to_string_lossy().into_owned(),
            files: summary.files,
            bytes: summary.bytes,
            requires_restart: true,
            source_removal_scheduled: summary.source_removal_scheduled,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMigrationDto {
    pub target_path: String,
    pub database_bytes: u64,
    pub backup_files: usize,
    pub backup_bytes: u64,
    pub requires_restart: bool,
    pub source_removal_scheduled: bool,
}

impl From<SystemMigrationSummary> for SystemMigrationDto {
    fn from(summary: SystemMigrationSummary) -> Self {
        Self {
            target_path: summary.target.to_string_lossy().into_owned(),
            database_bytes: summary.database_bytes,
            backup_files: summary.backup_files,
            backup_bytes: summary.backup_bytes,
            requires_restart: true,
            source_removal_scheduled: summary.source_removal_scheduled,
        }
    }
}
