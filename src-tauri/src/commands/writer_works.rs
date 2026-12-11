use tauri::{AppHandle, State};

use crate::app::state::AppState;
use crate::application::writer_import::{
    WriterImportAppendInput, WriterImportCommitChapter, WriterImportCommitInput,
    WriterImportService,
};
use crate::application::writer_import_session::{
    WriterImportFinishResult, WriterImportPreviewChapter, WriterImportSessionSummary,
};
use crate::application::writer_work_covers::WriterWorkCoverService;
use crate::application::writer_works::{
    CreateWriterWorkInput, DeskOrderItem, UpdateWriterWorkInput, WriterWorkService,
};
use crate::dto::writer_work::{
    AppendWriterImportInputDto, BeginWriterImportInputDto, CancelWriterImportInputDto,
    CommitWriterImportInputDto, CreateWriterWorkInputDto, FinishWriterImportInputDto,
    ListWriterWorksInputDto, MoveWriterWorkGroupInputDto, PrepareWriterImportInputDto,
    ReadWriterImportBatchInputDto, ReorderWriterDeskInputDto, SetWriterWorkCoverInputDto,
    SetWriterWorkHiddenInputDto, StageWriterImportBatchInputDto, UpdateWriterWorkInputDto,
    WriterImportAppendResultDto, WriterImportChapterPreviewDto, WriterImportPreviewDto,
    WriterImportResultDto, WriterWorkDto,
};
use crate::events::emit_writer_import_progress;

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

#[tauri::command]
pub async fn writer_import_prepare(
    state: State<'_, AppState>,
    input: PrepareWriterImportInputDto,
) -> Result<WriterImportPreviewDto, crate::error::AppError> {
    let preview = WriterImportService::new(&state.pool, &state.storage).prepare(&input.path)?;

    Ok(WriterImportPreviewDto {
        title: preview.title,
        author: preview.author,
        description: preview.description,
        format: preview.format.as_str().to_string(),
        chapters: preview
            .chapters
            .into_iter()
            .map(|chapter| WriterImportChapterPreviewDto {
                title: chapter.title,
                text: chapter.text,
                volume_title: chapter.volume_title,
            })
            .collect(),
        warnings: preview.warnings,
    })
}

#[tauri::command]
pub async fn writer_import_begin(
    state: State<'_, AppState>,
    input: BeginWriterImportInputDto,
) -> Result<WriterImportSessionSummary, crate::error::AppError> {
    let service = WriterImportService::new(&state.pool, &state.storage);

    if let Some(work_id) = input.work_id.as_deref() {
        service.ensure_target_work(work_id).await?;
    }

    let preview = service.prepare(&input.path)?;
    state
        .import_sessions
        .create(preview, &input.path, input.work_id)
}

#[tauri::command]
pub fn writer_import_read_batch(
    state: State<'_, AppState>,
    input: ReadWriterImportBatchInputDto,
) -> Result<Vec<WriterImportPreviewChapter>, crate::error::AppError> {
    state
        .import_sessions
        .read_batch(&input.session_id, input.offset, input.limit)
}

#[tauri::command]
pub fn writer_import_cancel(
    state: State<'_, AppState>,
    input: CancelWriterImportInputDto,
) -> Result<(), crate::error::AppError> {
    state.import_sessions.cancel(&input.session_id)
}

#[tauri::command]
pub fn writer_import_stage_batch(
    state: State<'_, AppState>,
    input: StageWriterImportBatchInputDto,
) -> Result<usize, crate::error::AppError> {
    let chapters = input
        .chapters
        .into_iter()
        .map(|chapter| WriterImportCommitChapter {
            title: chapter.title,
            content_json: chapter.content_json,
            volume_title: chapter.volume_title,
        })
        .collect();

    state
        .import_sessions
        .stage_batch(&input.session_id, chapters)
}

#[tauri::command]
pub async fn writer_import_finish(
    state: State<'_, AppState>,
    input: FinishWriterImportInputDto,
) -> Result<WriterImportFinishResult, crate::error::AppError> {
    state
        .import_sessions
        .finish(
            &state.pool,
            &state.storage,
            &input.session_id,
            input.title,
            input.author,
            input.description,
        )
        .await
}

#[tauri::command]
pub async fn writer_import_commit(
    app: AppHandle,
    state: State<'_, AppState>,
    input: CommitWriterImportInputDto,
) -> Result<WriterImportResultDto, crate::error::AppError> {
    let progress = |processed, total| emit_writer_import_progress(&app, processed, total);
    let result = WriterImportService::new(&state.pool, &state.storage)
        .commit_with_progress(
            WriterImportCommitInput {
                title: input.title,
                author: input.author,
                description: input.description,
                chapters: input
                    .chapters
                    .into_iter()
                    .map(|chapter| WriterImportCommitChapter {
                        title: chapter.title,
                        content_json: chapter.content_json,
                        volume_title: chapter.volume_title,
                    })
                    .collect(),
                source_path: input.source_path,
            },
            Some(&progress),
        )
        .await?;

    Ok(WriterImportResultDto {
        work_id: result.work_id,
        title: result.title,
        chapters: result.chapters,
    })
}

#[tauri::command]
pub async fn writer_import_append(
    app: AppHandle,
    state: State<'_, AppState>,
    input: AppendWriterImportInputDto,
) -> Result<WriterImportAppendResultDto, crate::error::AppError> {
    let progress = |processed, total| emit_writer_import_progress(&app, processed, total);
    let result = WriterImportService::new(&state.pool, &state.storage)
        .append_with_progress(
            WriterImportAppendInput {
                work_id: input.work_id,
                chapters: input
                    .chapters
                    .into_iter()
                    .map(|chapter| WriterImportCommitChapter {
                        title: chapter.title,
                        content_json: chapter.content_json,
                        volume_title: chapter.volume_title,
                    })
                    .collect(),
                source_path: input.source_path,
            },
            Some(&progress),
        )
        .await?;

    Ok(WriterImportAppendResultDto {
        work_id: result.work_id,
        chapters: result.chapters,
        document_ids: result.document_ids,
    })
}
