use tauri::State;

use crate::app::state::AppState;
use crate::application::excerpts::{CreateExcerptInput, ExcerptService};
use crate::dto::excerpt::{CreateExcerptInputDto, ExcerptDto, UpdateExcerptNoteInputDto};

#[tauri::command]
pub async fn excerpts_list(
    state: State<'_, AppState>,
    book_id: Option<String>,
    limit: Option<u32>,
) -> Result<Vec<ExcerptDto>, crate::error::AppError> {
    let excerpts = ExcerptService::new(&state.pool)
        .list(book_id.as_deref(), limit)
        .await?;

    Ok(excerpts.into_iter().map(ExcerptDto::from).collect())
}

#[tauri::command]
pub async fn excerpts_create(
    state: State<'_, AppState>,
    input: CreateExcerptInputDto,
) -> Result<ExcerptDto, crate::error::AppError> {
    let excerpt = ExcerptService::new(&state.pool)
        .create(CreateExcerptInput {
            book_id: input.book_id,
            locator_json: input.locator_json,
            content: input.content,
            note: input.note,
        })
        .await?;

    Ok(ExcerptDto::from(excerpt))
}

#[tauri::command]
pub async fn excerpts_update_note(
    state: State<'_, AppState>,
    input: UpdateExcerptNoteInputDto,
) -> Result<ExcerptDto, crate::error::AppError> {
    let excerpt = ExcerptService::new(&state.pool)
        .update_note(&input.book_id, &input.excerpt_id, input.note)
        .await?;

    Ok(ExcerptDto::from(excerpt))
}

#[tauri::command]
pub async fn excerpts_delete(
    state: State<'_, AppState>,
    book_id: String,
    excerpt_id: String,
) -> Result<(), crate::error::AppError> {
    ExcerptService::new(&state.pool)
        .delete(&book_id, &excerpt_id)
        .await
}
