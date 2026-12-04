use tauri::State;

use crate::app::state::AppState;
use crate::application::books::BookService;
use crate::dto::app::AppInfoDto;
use crate::dto::system::StorageInfoDto;
use crate::error::AppError;

#[tauri::command]
pub fn system_get_app_info() -> AppInfoDto {
    AppInfoDto {
        name: "Ripple".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
    }
}

#[tauri::command]
pub async fn system_get_storage_info(
    state: State<'_, AppState>,
) -> Result<StorageInfoDto, AppError> {
    let size = std::fs::metadata(&state.db_path)
        .map(|metadata| metadata.len())
        .unwrap_or(0);

    let book_count = BookService::new(&state.pool).count().await?;

    Ok(StorageInfoDto {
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
