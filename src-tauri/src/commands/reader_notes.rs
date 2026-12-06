use tauri::State;

use crate::app::state::AppState;
use crate::application::reader_notes::{CreateReaderNoteInput, ReaderNoteService};
use crate::dto::reader_note::{CreateReaderNoteInputDto, ReaderNoteDto, UpdateReaderNoteInputDto};
use crate::error::AppError;

#[tauri::command]
pub async fn reader_notes_list(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<ReaderNoteDto>, AppError> {
    ReaderNoteService::new(&state.pool)
        .list(book_id)
        .await
        .map(|notes| notes.into_iter().map(ReaderNoteDto::from).collect())
}

#[tauri::command]
pub async fn reader_notes_create(
    state: State<'_, AppState>,
    input: CreateReaderNoteInputDto,
) -> Result<ReaderNoteDto, AppError> {
    ReaderNoteService::new(&state.pool)
        .create(CreateReaderNoteInput {
            book_id: input.book_id,
            locator_json: input.locator_json,
            quote: input.quote,
            content: input.content,
        })
        .await
        .map(ReaderNoteDto::from)
}

#[tauri::command]
pub async fn reader_notes_update(
    state: State<'_, AppState>,
    input: UpdateReaderNoteInputDto,
) -> Result<ReaderNoteDto, AppError> {
    ReaderNoteService::new(&state.pool)
        .update(&input.id, input.content)
        .await
        .map(ReaderNoteDto::from)
}

#[tauri::command]
pub async fn reader_notes_delete(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    ReaderNoteService::new(&state.pool).delete(&id).await
}
