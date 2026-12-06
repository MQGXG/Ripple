use tauri::State;

use crate::app::state::AppState;
use crate::application::tags::TagService;
use crate::dto::tag::TagUsageDto;

#[tauri::command]
pub async fn tags_list(
    state: State<'_, AppState>,
) -> Result<Vec<TagUsageDto>, crate::error::AppError> {
    let tags = TagService::new(&state.pool).list().await?;

    Ok(tags.into_iter().map(TagUsageDto::from).collect())
}
