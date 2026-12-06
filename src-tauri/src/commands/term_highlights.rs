use tauri::State;

use crate::app::state::AppState;
use crate::application::term_highlights::{
    CreateTermHighlightInput, TermHighlightService, UpdateTermHighlightInput,
};
use crate::dto::term_highlight::{
    ContentColorSettingsDto, CreateTermHighlightInputDto, TermHighlightDto,
    TermHighlightExportResultDto, TermHighlightImportResultDto, TermHighlightTransferInputDto,
    UpdateTermHighlightInputDto,
};
use crate::error::AppError;

#[tauri::command]
pub async fn term_highlights_list(
    state: State<'_, AppState>,
    book_id: Option<String>,
) -> Result<Vec<TermHighlightDto>, AppError> {
    let highlights = TermHighlightService::new(&state.pool).list(book_id).await?;

    Ok(highlights.into_iter().map(TermHighlightDto::from).collect())
}

#[tauri::command]
pub async fn term_highlights_create(
    state: State<'_, AppState>,
    input: CreateTermHighlightInputDto,
) -> Result<TermHighlightDto, AppError> {
    let highlight = TermHighlightService::new(&state.pool)
        .create(CreateTermHighlightInput {
            book_id: input.book_id,
            color: input.color,
            terms: input.terms,
        })
        .await?;

    Ok(TermHighlightDto::from(highlight))
}

#[tauri::command]
pub async fn term_highlights_update(
    state: State<'_, AppState>,
    input: UpdateTermHighlightInputDto,
) -> Result<TermHighlightDto, AppError> {
    let highlight = TermHighlightService::new(&state.pool)
        .update(UpdateTermHighlightInput {
            id: input.id,
            book_id: input.book_id,
            color: input.color,
            terms: input.terms,
        })
        .await?;

    Ok(TermHighlightDto::from(highlight))
}

#[tauri::command]
pub async fn term_highlights_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), AppError> {
    TermHighlightService::new(&state.pool).delete(&id).await
}

#[tauri::command]
pub async fn content_color_settings_get(
    state: State<'_, AppState>,
) -> Result<ContentColorSettingsDto, AppError> {
    TermHighlightService::new(&state.pool)
        .content_color_settings()
        .await
        .map(ContentColorSettingsDto::from)
}

#[tauri::command]
pub async fn content_color_settings_set(
    state: State<'_, AppState>,
    settings: ContentColorSettingsDto,
) -> Result<ContentColorSettingsDto, AppError> {
    TermHighlightService::new(&state.pool)
        .save_content_color_settings(settings.into())
        .await
        .map(ContentColorSettingsDto::from)
}

#[tauri::command]
pub async fn term_highlights_export(
    state: State<'_, AppState>,
    input: TermHighlightTransferInputDto,
) -> Result<TermHighlightExportResultDto, AppError> {
    let result = TermHighlightService::new(&state.pool)
        .export(&input.path)
        .await?;

    Ok(TermHighlightExportResultDto {
        count: result.count,
        path: result.path,
    })
}

#[tauri::command]
pub async fn term_highlights_import(
    state: State<'_, AppState>,
    input: TermHighlightTransferInputDto,
) -> Result<TermHighlightImportResultDto, AppError> {
    let imported = TermHighlightService::new(&state.pool)
        .import(&input.path)
        .await?;

    Ok(TermHighlightImportResultDto { imported })
}
