use tauri::State;

use crate::app::state::AppState;
use crate::application::memo_files::{export_memo_docx, export_memo_epub, parse_memo_file};
use crate::application::memos::{
    CreateMemoInput, ListMemosInput, MemoService, RenameMemoInput, UpdateMemoInput,
};
use crate::dto::memo::{
    CreateMemoInputDto, ExportMemoDocxInputDto, ExportMemoEpubInputDto, ListMemosInputDto,
    MemoDetailDto, MemoDocxExportDto, MemoEpubExportDto, MemoFileImportDto, MemoListDto,
    ParseMemoFileInputDto, RenameMemoInputDto, UpdateMemoInputDto,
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

#[tauri::command]
pub fn memos_parse_file(
    input: ParseMemoFileInputDto,
) -> Result<MemoFileImportDto, crate::error::AppError> {
    parse_memo_file(&input.path).map(MemoFileImportDto::from)
}

#[tauri::command]
pub async fn memos_export_docx(
    state: State<'_, AppState>,
    input: ExportMemoDocxInputDto,
) -> Result<MemoDocxExportDto, crate::error::AppError> {
    let result = export_memo_docx(&state.pool, &state.storage, &input.id, &input.path).await?;

    Ok(MemoDocxExportDto {
        path: result.path,
        bytes: result.bytes,
        warnings: result.warnings,
    })
}

#[tauri::command]
pub async fn memos_export_epub(
    state: State<'_, AppState>,
    input: ExportMemoEpubInputDto,
) -> Result<MemoEpubExportDto, crate::error::AppError> {
    let result = export_memo_epub(&state.pool, &state.storage, &input.id, &input.path).await?;

    Ok(MemoEpubExportDto {
        path: result.path,
        bytes: result.bytes,
        warnings: result.warnings,
    })
}
