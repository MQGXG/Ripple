use tauri::State;

use crate::app::state::AppState;
use crate::application::document_folders::{
    CreateDocumentFolderInput, DocumentFolderService, RenameDocumentFolderInput,
};
use crate::dto::document::{
    CreateDocumentFolderInputDto, DocumentFolderDeleteDto, DocumentFolderDto,
    ListDocumentFoldersInputDto, RenameDocumentFolderInputDto,
};

#[tauri::command]
pub async fn document_folders_list(
    state: State<'_, AppState>,
    input: ListDocumentFoldersInputDto,
) -> Result<Vec<DocumentFolderDto>, crate::error::AppError> {
    let folders = DocumentFolderService::new(&state.pool)
        .list(input.work_id)
        .await?;
    Ok(folders.into_iter().map(DocumentFolderDto::from).collect())
}

#[tauri::command]
pub async fn document_folders_create(
    state: State<'_, AppState>,
    input: CreateDocumentFolderInputDto,
) -> Result<DocumentFolderDto, crate::error::AppError> {
    let folder = DocumentFolderService::new(&state.pool)
        .create(CreateDocumentFolderInput {
            work_id: input.work_id,
            name: input.name,
            parent_id: input.parent_id,
        })
        .await?;

    Ok(DocumentFolderDto::from(
        crate::domain::document::DocumentFolderSummary {
            folder,
            document_count: 0,
        },
    ))
}

#[tauri::command]
pub async fn document_folders_rename(
    state: State<'_, AppState>,
    input: RenameDocumentFolderInputDto,
) -> Result<DocumentFolderDto, crate::error::AppError> {
    let summary = DocumentFolderService::new(&state.pool)
        .rename(RenameDocumentFolderInput {
            id: input.id,
            name: input.name,
        })
        .await?;

    Ok(DocumentFolderDto::from(summary))
}

#[tauri::command]
pub async fn document_folders_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<DocumentFolderDeleteDto, crate::error::AppError> {
    let moved_documents = DocumentFolderService::new(&state.pool).delete(&id).await?;
    Ok(DocumentFolderDeleteDto { moved_documents })
}
