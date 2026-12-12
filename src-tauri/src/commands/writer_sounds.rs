use tauri::State;

use crate::app::state::AppState;
use crate::application::writer_sounds::WriterSoundService;
use crate::dto::writer_sound::{ImportWriterSoundInputDto, WriterSoundDto};

#[tauri::command]
pub async fn writer_sounds_list(
    state: State<'_, AppState>,
) -> Result<Vec<WriterSoundDto>, crate::error::AppError> {
    let sounds = WriterSoundService::new(&state.pool, &state.storage)
        .list()
        .await?;

    Ok(sounds.into_iter().map(WriterSoundDto::from).collect())
}

#[tauri::command]
pub async fn writer_sounds_import(
    state: State<'_, AppState>,
    input: ImportWriterSoundInputDto,
) -> Result<WriterSoundDto, crate::error::AppError> {
    let sound = WriterSoundService::new(&state.pool, &state.storage)
        .import(&input.source_path, input.name.as_deref())
        .await?;

    Ok(WriterSoundDto::from(sound))
}

#[tauri::command]
pub async fn writer_sounds_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    WriterSoundService::new(&state.pool, &state.storage)
        .delete(&id)
        .await
}
