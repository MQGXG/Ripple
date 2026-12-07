use tauri::State;

use crate::app::state::AppState;
use crate::application::writer_fonts::WriterFontService;
use crate::dto::writer_font::{ImportWriterFontInputDto, WriterFontDto};

#[tauri::command]
pub async fn writer_fonts_list(
    state: State<'_, AppState>,
) -> Result<Vec<WriterFontDto>, crate::error::AppError> {
    let fonts = WriterFontService::new(&state.pool, &state.storage)
        .list()
        .await?;

    Ok(fonts.into_iter().map(WriterFontDto::from).collect())
}

#[tauri::command]
pub async fn writer_fonts_import(
    state: State<'_, AppState>,
    input: ImportWriterFontInputDto,
) -> Result<WriterFontDto, crate::error::AppError> {
    let font = WriterFontService::new(&state.pool, &state.storage)
        .import(&input.source_path, input.name.as_deref())
        .await?;

    Ok(WriterFontDto::from(font))
}

#[tauri::command]
pub async fn writer_fonts_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    WriterFontService::new(&state.pool, &state.storage)
        .delete(&id)
        .await
}
