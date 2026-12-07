use tauri::State;

use crate::app::state::AppState;
use crate::application::writer_work_covers::WriterWorkCoverService;
use crate::application::writer_works::{
    CreateWriterWorkInput, DeskOrderItem, UpdateWriterWorkInput, WriterWorkService,
};
use crate::dto::writer_work::{
    CreateWriterWorkInputDto, ListWriterWorksInputDto, MoveWriterWorkGroupInputDto,
    ReorderWriterDeskInputDto, SetWriterWorkCoverInputDto, SetWriterWorkHiddenInputDto,
    UpdateWriterWorkInputDto, WriterWorkDto,
};

#[tauri::command]
pub async fn writer_works_list(
    state: State<'_, AppState>,
    input: ListWriterWorksInputDto,
) -> Result<Vec<WriterWorkDto>, crate::error::AppError> {
    let works = WriterWorkService::new(&state.pool)
        .list(
            input.include_deleted.unwrap_or(false),
            input.include_hidden.unwrap_or(false),
        )
        .await?;

    Ok(works.into_iter().map(WriterWorkDto::from).collect())
}

#[tauri::command]
pub async fn writer_works_create(
    state: State<'_, AppState>,
    input: CreateWriterWorkInputDto,
) -> Result<WriterWorkDto, crate::error::AppError> {
    let work = WriterWorkService::new(&state.pool)
        .create(CreateWriterWorkInput {
            title: input.title,
            author: input.author,
            description: input.description,
        })
        .await?;

    Ok(WriterWorkDto::from(work))
}

#[tauri::command]
pub async fn writer_works_update(
    state: State<'_, AppState>,
    input: UpdateWriterWorkInputDto,
) -> Result<WriterWorkDto, crate::error::AppError> {
    let work = WriterWorkService::new(&state.pool)
        .update(UpdateWriterWorkInput {
            id: input.id,
            title: input.title,
            author: input.author,
            description: input.description,
        })
        .await?;

    Ok(WriterWorkDto::from(work))
}

#[tauri::command]
pub async fn writer_works_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    WriterWorkService::new(&state.pool).delete(&id).await
}

#[tauri::command]
pub async fn writer_works_restore(
    state: State<'_, AppState>,
    id: String,
) -> Result<WriterWorkDto, crate::error::AppError> {
    let work = WriterWorkService::new(&state.pool).restore(&id).await?;
    Ok(WriterWorkDto::from(work))
}

#[tauri::command]
pub async fn writer_works_set_cover(
    state: State<'_, AppState>,
    input: SetWriterWorkCoverInputDto,
) -> Result<WriterWorkDto, crate::error::AppError> {
    WriterWorkCoverService::new(&state.pool, &state.storage)
        .set(&input.id, &input.source_path)
        .await?;

    let work = WriterWorkService::new(&state.pool)
        .get_summary(&input.id)
        .await?;
    Ok(WriterWorkDto::from(work))
}

#[tauri::command]
pub async fn writer_works_clear_cover(
    state: State<'_, AppState>,
    id: String,
) -> Result<WriterWorkDto, crate::error::AppError> {
    WriterWorkCoverService::new(&state.pool, &state.storage)
        .clear(&id)
        .await?;

    let work = WriterWorkService::new(&state.pool).get_summary(&id).await?;
    Ok(WriterWorkDto::from(work))
}

#[tauri::command]
pub async fn writer_works_set_hidden(
    state: State<'_, AppState>,
    input: SetWriterWorkHiddenInputDto,
) -> Result<WriterWorkDto, crate::error::AppError> {
    let work = WriterWorkService::new(&state.pool)
        .set_hidden(&input.id, input.hidden)
        .await?;
    Ok(WriterWorkDto::from(work))
}

#[tauri::command]
pub async fn writer_works_move_to_group(
    state: State<'_, AppState>,
    input: MoveWriterWorkGroupInputDto,
) -> Result<WriterWorkDto, crate::error::AppError> {
    let work = WriterWorkService::new(&state.pool)
        .move_to_group(&input.id, input.group_id)
        .await?;
    Ok(WriterWorkDto::from(work))
}

#[tauri::command]
pub async fn writer_works_purge(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    WriterWorkService::new(&state.pool)
        .purge(&id, &state.storage)
        .await
}

#[tauri::command]
pub async fn writer_desk_reorder(
    state: State<'_, AppState>,
    input: ReorderWriterDeskInputDto,
) -> Result<(), crate::error::AppError> {
    let items = input
        .items
        .into_iter()
        .map(|item| DeskOrderItem {
            kind: item.kind,
            id: item.id,
        })
        .collect();

    WriterWorkService::new(&state.pool).reorder(items).await
}
