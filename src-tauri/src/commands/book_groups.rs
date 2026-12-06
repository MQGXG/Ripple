use tauri::State;

use crate::app::state::AppState;
use crate::application::book_groups::BookGroupService;
use crate::dto::book::{BookGroupDto, BookGroupsDto};
use crate::error::AppError;

const MAX_ID_CHARS: usize = 64;
const MAX_GROUP_NAME_CHARS: usize = 40;

#[tauri::command]
pub async fn book_groups_list(state: State<'_, AppState>) -> Result<BookGroupsDto, AppError> {
    let (groups, ungrouped_count) = BookGroupService::new(&state.pool).list().await?;

    Ok(BookGroupsDto {
        groups: groups.into_iter().map(BookGroupDto::from).collect(),
        ungrouped_count,
    })
}

#[tauri::command]
pub async fn book_groups_create(
    state: State<'_, AppState>,
    name: String,
) -> Result<BookGroupDto, AppError> {
    validate_group_name(&name)?;
    let group = BookGroupService::new(&state.pool).create(&name).await?;

    Ok(BookGroupDto::from(group))
}

#[tauri::command]
pub async fn book_groups_rename(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<BookGroupDto, AppError> {
    validate_id(&id)?;
    validate_group_name(&name)?;
    let group = BookGroupService::new(&state.pool)
        .rename(id.trim(), &name)
        .await?;

    Ok(BookGroupDto::from(group))
}

#[tauri::command]
pub async fn book_groups_delete(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    validate_id(&id)?;
    BookGroupService::new(&state.pool).delete(id.trim()).await
}

#[tauri::command]
pub async fn books_assign_group(
    state: State<'_, AppState>,
    book_id: String,
    group_id: Option<String>,
) -> Result<(), AppError> {
    validate_id(&book_id)?;

    if let Some(group_id) = group_id.as_deref() {
        validate_id(group_id)?;
    }

    BookGroupService::new(&state.pool)
        .assign(book_id.trim(), group_id.as_deref().map(str::trim))
        .await
}

fn validate_group_name(name: &str) -> Result<(), AppError> {
    let name = name.trim();
    let length = name.chars().count();

    if length == 0 || length > MAX_GROUP_NAME_CHARS {
        return Err(AppError::business(
            "BOOK_GROUP_INVALID_NAME",
            format!("分组名称需为 1-{MAX_GROUP_NAME_CHARS} 个字符"),
        ));
    }

    Ok(())
}

fn validate_id(id: &str) -> Result<(), AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > MAX_ID_CHARS {
        return Err(AppError::business("BOOK_GROUP_INVALID_ID", "ID 格式不正确"));
    }

    Ok(())
}
