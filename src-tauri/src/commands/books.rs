use tauri::State;

use crate::app::state::AppState;
use crate::application::books::BookService;
use crate::dto::book::BookSummaryDto;
use crate::error::AppError;

#[tauri::command]
pub async fn books_list(state: State<'_, AppState>) -> Result<Vec<BookSummaryDto>, AppError> {
    let service = BookService::new(&state.pool);
    let books = service.list(200).await?;

    Ok(books.into_iter().map(BookSummaryDto::from).collect())
}
