use tauri::State;

use crate::app::state::AppState;
use crate::application::notes::{CreateNoteInput, ListNotesInput, NoteService, UpdateNoteInput};
use crate::dto::note::{CreateNoteInputDto, NoteDto, UpdateNoteInputDto};

#[tauri::command]
pub async fn notes_list(
    state: State<'_, AppState>,
    tag_id: Option<String>,
    query: Option<String>,
    limit: Option<u32>,
) -> Result<Vec<NoteDto>, crate::error::AppError> {
    let notes = NoteService::new(&state.pool)
        .list(ListNotesInput {
            tag_id,
            query,
            limit,
        })
        .await?;

    Ok(notes.into_iter().map(NoteDto::from).collect())
}

#[tauri::command]
pub async fn notes_create(
    state: State<'_, AppState>,
    input: CreateNoteInputDto,
) -> Result<NoteDto, crate::error::AppError> {
    let note = NoteService::new(&state.pool)
        .create(CreateNoteInput {
            title: input.title,
            content: input.content,
            tags: input.tags,
            citation_excerpt_ids: input.citation_excerpt_ids,
        })
        .await?;

    Ok(NoteDto::from(note))
}

#[tauri::command]
pub async fn notes_update(
    state: State<'_, AppState>,
    input: UpdateNoteInputDto,
) -> Result<NoteDto, crate::error::AppError> {
    let note = NoteService::new(&state.pool)
        .update(UpdateNoteInput {
            id: input.id,
            title: input.title,
            content: input.content,
            tags: input.tags,
            citation_excerpt_ids: input.citation_excerpt_ids,
        })
        .await?;

    Ok(NoteDto::from(note))
}

#[tauri::command]
pub async fn notes_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    NoteService::new(&state.pool).delete(&id).await
}
