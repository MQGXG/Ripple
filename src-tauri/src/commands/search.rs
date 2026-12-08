use tauri::State;

use crate::app::state::AppState;
use crate::application::search::{SearchInput, SearchService};
use crate::dto::search::{SearchInputDto, SearchResultDto};
use crate::error::AppError;

#[tauri::command]
pub async fn search_all(
    state: State<'_, AppState>,
    input: SearchInputDto,
) -> Result<Vec<SearchResultDto>, AppError> {
    let results = SearchService::new(&state.pool)
        .search(SearchInput {
            query: input.query,
            limit: input.limit,
            work_id: input.work_id,
        })
        .await?;

    Ok(results.into_iter().map(SearchResultDto::from).collect())
}
