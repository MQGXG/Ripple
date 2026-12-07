use tauri::State;

use crate::app::state::AppState;
use crate::application::writer_work_groups::WriterWorkGroupService;
use crate::dto::writer_work::{
    CreateWriterWorkGroupInputDto, ListWriterWorkGroupsInputDto, RenameWriterWorkGroupInputDto,
    SetWriterWorkGroupHiddenInputDto, WriterWorkGroupDto,
};

#[tauri::command]
pub async fn writer_work_groups_list(
    state: State<'_, AppState>,
    input: ListWriterWorkGroupsInputDto,
) -> Result<Vec<WriterWorkGroupDto>, crate::error::AppError> {
    let groups = WriterWorkGroupService::new(&state.pool)
        .list(input.include_hidden.unwrap_or(false))
        .await?;

    Ok(groups.into_iter().map(WriterWorkGroupDto::from).collect())
}

#[tauri::command]
pub async fn writer_work_groups_create(
    state: State<'_, AppState>,
    input: CreateWriterWorkGroupInputDto,
) -> Result<WriterWorkGroupDto, crate::error::AppError> {
    let group = WriterWorkGroupService::new(&state.pool)
        .create(&input.name)
        .await?;
    Ok(WriterWorkGroupDto::from(group))
}

#[tauri::command]
pub async fn writer_work_groups_rename(
    state: State<'_, AppState>,
    input: RenameWriterWorkGroupInputDto,
) -> Result<WriterWorkGroupDto, crate::error::AppError> {
    let group = WriterWorkGroupService::new(&state.pool)
        .rename(&input.id, &input.name)
        .await?;
    Ok(WriterWorkGroupDto::from(group))
}

#[tauri::command]
pub async fn writer_work_groups_set_hidden(
    state: State<'_, AppState>,
    input: SetWriterWorkGroupHiddenInputDto,
) -> Result<WriterWorkGroupDto, crate::error::AppError> {
    let group = WriterWorkGroupService::new(&state.pool)
        .set_hidden(&input.id, input.hidden)
        .await?;
    Ok(WriterWorkGroupDto::from(group))
}

#[tauri::command]
pub async fn writer_work_groups_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    WriterWorkGroupService::new(&state.pool).delete(&id).await
}
