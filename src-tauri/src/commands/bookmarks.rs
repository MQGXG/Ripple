use tauri::State;

use crate::app::state::AppState;
use crate::application::bookmarks::{BookmarkService, CreateBookmarkInput};
use crate::dto::bookmark::{BookmarkDto, CreateBookmarkInputDto};
use crate::error::AppError;

const MAX_ID_CHARS: usize = 64;

#[tauri::command]
pub async fn bookmarks_create(
    state: State<'_, AppState>,
    input: CreateBookmarkInputDto,
) -> Result<BookmarkDto, AppError> {
    validate_id(&input.book_id, "书籍 ID")?;

    let bookmark = BookmarkService::new(&state.pool)
        .create(CreateBookmarkInput {
            book_id: input.book_id.trim().to_string(),
            locator_json: input.locator_json,
            label: input.label,
        })
        .await?;

    Ok(BookmarkDto::from(bookmark))
}

#[tauri::command]
pub async fn bookmarks_list(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<BookmarkDto>, AppError> {
    validate_id(&book_id, "书籍 ID")?;
    let bookmarks = BookmarkService::new(&state.pool)
        .list(book_id.trim())
        .await?;

    Ok(bookmarks.into_iter().map(BookmarkDto::from).collect())
}

#[tauri::command]
pub async fn bookmarks_delete(
    state: State<'_, AppState>,
    book_id: String,
    bookmark_id: String,
) -> Result<(), AppError> {
    validate_id(&book_id, "书籍 ID")?;
    validate_id(&bookmark_id, "书签 ID")?;

    BookmarkService::new(&state.pool)
        .delete(book_id.trim(), bookmark_id.trim())
        .await
}

fn validate_id(id: &str, field: &str) -> Result<(), AppError> {
    let id = id.trim();

    if id.is_empty() {
        return Err(AppError::business(
            "BOOKMARK_INVALID_INPUT",
            format!("{field} 不能为空"),
        ));
    }

    if id.chars().count() > MAX_ID_CHARS {
        return Err(AppError::business(
            "BOOKMARK_INVALID_INPUT",
            format!("{field} 过长"),
        ));
    }

    Ok(())
}
