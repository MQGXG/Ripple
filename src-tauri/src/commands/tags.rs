use tauri::State;

use crate::app::state::AppState;
use crate::application::tags::TagService;
use crate::dto::tag::TagUsageDto;

#[tauri::command]
pub async fn tags_list(
    state: State<'_, AppState>,
    entity_type: Option<String>,
) -> Result<Vec<TagUsageDto>, crate::error::AppError> {
    let tags = TagService::new(&state.pool).list(entity_type).await?;

    Ok(tags.into_iter().map(TagUsageDto::from).collect())
}
