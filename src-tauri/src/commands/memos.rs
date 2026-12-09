use tauri::State;

use crate::app::state::AppState;
use crate::application::memos::{
    CreateMemoInput, ListMemosInput, MemoService, RenameMemoInput, UpdateMemoInput,
};
use crate::dto::memo::{
    CreateMemoInputDto, ListMemosInputDto, MemoDetailDto, MemoListDto, RenameMemoInputDto,
    UpdateMemoInputDto,
};

#[tauri::command]
pub async fn memos_list(
    state: State<'_, AppState>,
    input: ListMemosInputDto,
) -> Result<MemoListDto, crate::error::AppError> {
    let page = MemoService::new(&state.pool)
        .list(ListMemosInput {
            status: input.status,
            query: input.query,
            limit: input.limit,
            offset: input.offset,
        })
        .await?;

    Ok(MemoListDto::from(page))
}

#[tauri::command]
pub async fn memos_get(
    state: State<'_, AppState>,
    id: String,
) -> Result<MemoDetailDto, crate::error::AppError> {
    let memo = MemoService::new(&state.pool).get(&id).await?;
    MemoDetailDto::try_from(memo)
}

#[tauri::command]
pub async fn memos_create(
    state: State<'_, AppState>,
    input: CreateMemoInputDto,
) -> Result<MemoDetailDto, crate::error::AppError> {
    let memo = MemoService::new(&state.pool)
        .create(CreateMemoInput {
            title: input.title,
            content_json: input.content_json,
        })
        .await?;

    MemoDetailDto::try_from(memo)
}

#[tauri::command]
pub async fn memos_update(
    state: State<'_, AppState>,
    input: UpdateMemoInputDto,
) -> Result<MemoDetailDto, crate::error::AppError> {
    let memo = MemoService::new(&state.pool)
        .update(UpdateMemoInput {
            id: input.id,
            base_revision: input.base_revision,
            content_json: input.content_json,
        })
        .await?;

    MemoDetailDto::try_from(memo)
}

#[tauri::command]
pub async fn memos_rename(
    state: State<'_, AppState>,
    input: RenameMemoInputDto,
) -> Result<MemoDetailDto, crate::error::AppError> {
    let memo = MemoService::new(&state.pool)
        .rename(RenameMemoInput {
            id: input.id,
            title: input.title,
        })
        .await?;

    MemoDetailDto::try_from(memo)
}

#[tauri::command]
pub async fn memos_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    MemoService::new(&state.pool).delete(&id).await
}

#[tauri::command]
pub async fn memos_restore(
    state: State<'_, AppState>,
    id: String,
) -> Result<MemoDetailDto, crate::error::AppError> {
    let memo = MemoService::new(&state.pool).restore(&id).await?;
    MemoDetailDto::try_from(memo)
}

#[tauri::command]
pub async fn memos_purge(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    MemoService::new(&state.pool).purge(&id).await
}
