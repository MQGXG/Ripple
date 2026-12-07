use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfoDto {
    pub database_path: String,
    pub database_size_bytes: u64,
    pub library_root: String,
    pub books_dir: String,
    pub attachments_dir: String,
    pub covers_dir: String,
    pub cache_dir: String,
    pub backups_dir: String,
    pub book_count: i64,
}
