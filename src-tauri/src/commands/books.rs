use serde::Serialize;
use tauri::State;

use crate::app::state::AppState;
use crate::error::AppError;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BookSummary {
    pub id: String,
    pub title: String,
    pub format: String,
    pub updated_at: String,
}

#[tauri::command]
pub async fn books_list(state: State<'_, AppState>) -> Result<Vec<BookSummary>, AppError> {
    let rows: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT id, title, source_format, updated_at
         FROM books
         WHERE deleted_at IS NULL
         ORDER BY updated_at DESC
         LIMIT 200",
    )
    .fetch_all(&state.pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|(id, title, format, updated_at)| BookSummary {
            id,
            title,
            format,
            updated_at,
        })
        .collect())
}
