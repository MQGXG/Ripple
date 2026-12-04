use serde::Serialize;
use tauri::State;

use crate::app::state::AppState;
use crate::application::books::BookService;
use crate::error::AppError;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookSummary {
    pub id: String,
    pub title: String,
    pub format: String,
    pub updated_at: String,
    pub is_favorite: bool,
}

#[tauri::command]
pub async fn books_list(state: State<'_, AppState>) -> Result<Vec<BookSummary>, AppError> {
    let service = BookService::new(&state.pool);
    let books = service.list(200).await?;

    Ok(books
        .into_iter()
        .map(|book| BookSummary {
            id: book.id,
            title: book.title,
            format: book.source_format,
            updated_at: book.updated_at,
            is_favorite: book.is_favorite,
        })
        .collect())
}
