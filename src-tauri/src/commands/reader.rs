use tauri::State;

use crate::app::state::AppState;
use crate::application::reader::{ReaderService, SaveProgressInput};
use crate::dto::reader::{ReadingProgressDto, RecentBookDto, SaveProgressInputDto};
use crate::error::AppError;

const MAX_ID_CHARS: usize = 64;

#[tauri::command]
pub async fn reader_get_progress(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Option<ReadingProgressDto>, AppError> {
    validate_id(&book_id)?;
    let progress = ReaderService::new(&state.pool)
        .get_progress(book_id.trim())
        .await?;

    Ok(progress.map(ReadingProgressDto::from))
}

#[tauri::command]
pub async fn reader_save_progress(
    state: State<'_, AppState>,
    input: SaveProgressInputDto,
) -> Result<ReadingProgressDto, AppError> {
    validate_id(&input.book_id)?;

    let saved = ReaderService::new(&state.pool)
        .save_progress(SaveProgressInput {
            book_id: input.book_id.trim().to_string(),
            locator_json: input.locator_json,
            progress_percent: input.progress_percent,
        })
        .await?;

    Ok(ReadingProgressDto::from(saved))
}

#[tauri::command]
pub async fn reader_get_recent(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<RecentBookDto>, AppError> {
    let recent = ReaderService::new(&state.pool)
        .list_recent(limit.unwrap_or(20))
        .await?;

    Ok(recent.into_iter().map(RecentBookDto::from).collect())
}

fn validate_id(id: &str) -> Result<(), AppError> {
    let id = id.trim();

    if id.is_empty() {
        return Err(AppError::business(
            "READER_INVALID_INPUT",
            "书籍 ID 不能为空",
        ));
    }

    if id.chars().count() > MAX_ID_CHARS {
        return Err(AppError::business("READER_INVALID_INPUT", "书籍 ID 过长"));
    }

    Ok(())
}
