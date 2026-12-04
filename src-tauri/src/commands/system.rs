use serde::Serialize;
use tauri::State;

use crate::app::state::AppState;
use crate::application::books::BookService;
use crate::error::AppError;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
}

#[tauri::command]
pub fn system_get_app_info() -> AppInfo {
    AppInfo {
        name: "Ripple".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StorageInfo {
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

#[tauri::command]
pub async fn system_get_storage_info(state: State<'_, AppState>) -> Result<StorageInfo, AppError> {
    let size = std::fs::metadata(&state.db_path)
        .map(|metadata| metadata.len())
        .unwrap_or(0);

    let book_count = BookService::new(&state.pool).count().await?;

    Ok(StorageInfo {
        database_path: state.db_path.to_string_lossy().into_owned(),
        database_size_bytes: size,
        library_root: state.storage.library_dir.to_string_lossy().into_owned(),
        books_dir: state.storage.books_dir.to_string_lossy().into_owned(),
        attachments_dir: state.storage.attachments_dir.to_string_lossy().into_owned(),
        covers_dir: state.storage.covers_dir.to_string_lossy().into_owned(),
        cache_dir: state.storage.cache_dir.to_string_lossy().into_owned(),
        backups_dir: state.storage.backups_dir.to_string_lossy().into_owned(),
        book_count,
    })
}
