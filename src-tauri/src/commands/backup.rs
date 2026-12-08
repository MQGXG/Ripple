use std::path::PathBuf;

use tauri::{AppHandle, State};

use crate::app::state::AppState;
use crate::application::backup::BackupService;
use crate::dto::backup::{
    BackupInspectionDto, BackupPathInputDto, BackupSummaryDto, CreateAutoBackupInputDto,
    CreateBackupInputDto, RestorePreparationDto,
};
use crate::error::AppError;

#[tauri::command]
pub async fn backup_create(
    state: State<'_, AppState>,
    input: CreateBackupInputDto,
) -> Result<BackupSummaryDto, AppError> {
    let summary = BackupService::new(&state.pool, &state.storage)
        .create_backup(&PathBuf::from(input.path))
        .await?;

    Ok(BackupSummaryDto::from(summary))
}

#[tauri::command]
pub async fn backup_create_auto(
    state: State<'_, AppState>,
    input: CreateAutoBackupInputDto,
) -> Result<BackupSummaryDto, AppError> {
    let summary = BackupService::new(&state.pool, &state.storage)
        .create_auto_backup(&PathBuf::from(input.directory), input.retention)
        .await?;

    Ok(BackupSummaryDto::from(summary))
}

#[tauri::command]
pub fn backup_inspect(
    state: State<'_, AppState>,
    input: BackupPathInputDto,
) -> Result<BackupInspectionDto, AppError> {
    let inspection =
        BackupService::new(&state.pool, &state.storage).inspect(&PathBuf::from(input.path))?;

    Ok(BackupInspectionDto::from(inspection))
}

#[tauri::command]
pub fn backup_prepare_restore(
    state: State<'_, AppState>,
    input: BackupPathInputDto,
) -> Result<RestorePreparationDto, AppError> {
    let preparation = BackupService::new(&state.pool, &state.storage)
        .prepare_restore(&PathBuf::from(input.path))?;

    Ok(RestorePreparationDto::from(preparation))
}

#[tauri::command]
pub fn app_restart(app: AppHandle) {
    app.restart();
}
