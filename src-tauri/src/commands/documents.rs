use tauri::State;

use crate::app::state::AppState;
use crate::application::document_assets::{DocumentAssetService, UploadDocumentAssetInput};
use crate::application::document_export::{DocumentExportService, ExportDocxInput};
use crate::application::document_history::{CleanupInput, DocumentHistoryService};
use crate::application::document_snapshots::{DocumentSnapshotInput, DocumentSnapshotService};
use crate::application::document_versions::{
    CreateManualVersionInput, DocumentVersionService, RestoreVersionInput,
};
use crate::application::documents::{
    CreateDocumentInput, DocumentService, ListDocumentTreeInput, ListDocumentsInput,
    MoveDocumentInput, RenameDocumentInput, ReorderDocumentsInput, UpdateDocumentInput,
};
use crate::application::documents_markdown::{DocumentMarkdownService, MarkdownFolderFile};
use crate::application::epub_export::{EpubExportService, ExportEpubInput};
use crate::dto::document::{
    CreateDocumentInputDto, CreateDocumentVersionInputDto, DocumentAssetDto, DocumentDetailDto,
    DocumentHistoryCleanupInputDto, DocumentHistoryCleanupResultDto, DocumentHistoryStatsDto,
    DocumentHistoryStatsInputDto, DocumentSnapshotInputDto, DocumentSnapshotResultDto,
    DocumentSummaryDto, DocumentTreeItemDto, DocumentVersionDetailDto, DocumentVersionSummaryDto,
    DocumentWordTotalInputDto, DocxExportResultDto, EpubExportResultDto, ExportDocxInputDto,
    ExportEpubInputDto, ExportMarkdownFolderInputDto, ExportMarkdownInputDto, ExportTextInputDto,
    GetDocumentVersionInputDto, ListDocumentTreeInputDto, ListDocumentsInputDto,
    MarkdownExportResultDto, MarkdownFileDto, MarkdownFolderExportResultDto, MoveDocumentInputDto,
    OutlineDocumentDto, RecentDocumentDto, RenameDocumentInputDto, ReorderDocumentsInputDto,
    RestoreDocumentVersionInputDto, UpdateDocumentInputDto, UploadDocumentAssetInputDto,
};

#[tauri::command]
pub async fn documents_list(
    state: State<'_, AppState>,
    input: ListDocumentsInputDto,
) -> Result<Vec<DocumentSummaryDto>, crate::error::AppError> {
    let documents = DocumentService::new(&state.pool)
        .list(ListDocumentsInput {
            work_id: input.work_id,
            folder_id: input.folder_id,
            status: input.status,
            scope: input.scope,
            query: input.query,
            limit: input.limit,
        })
        .await?;

    Ok(documents
        .into_iter()
        .map(DocumentSummaryDto::from)
        .collect())
}

#[tauri::command]
pub async fn documents_recent(
    state: State<'_, AppState>,
    limit: Option<u32>,
) -> Result<Vec<RecentDocumentDto>, crate::error::AppError> {
    let documents = DocumentService::new(&state.pool).list_recent(limit).await?;

    Ok(documents.into_iter().map(RecentDocumentDto::from).collect())
}

#[tauri::command]
pub async fn documents_tree(
    state: State<'_, AppState>,
    input: ListDocumentTreeInputDto,
) -> Result<Vec<DocumentTreeItemDto>, crate::error::AppError> {
    let items = DocumentService::new(&state.pool)
        .tree(ListDocumentTreeInput {
            work_id: input.work_id,
            query: input.query,
        })
        .await?;

    Ok(items.into_iter().map(DocumentTreeItemDto::from).collect())
}

#[tauri::command]
pub async fn documents_word_total(
    state: State<'_, AppState>,
    input: DocumentWordTotalInputDto,
) -> Result<i64, crate::error::AppError> {
    DocumentService::new(&state.pool)
        .total_word_count(Some(&input.work_id))
        .await
}

#[tauri::command]
pub async fn documents_create(
    state: State<'_, AppState>,
    input: CreateDocumentInputDto,
) -> Result<DocumentDetailDto, crate::error::AppError> {
    let outline_kind = input.outline_kind;
    let document = DocumentService::new(&state.pool)
        .create_with_outline_kind(
            CreateDocumentInput {
                work_id: input.work_id,
                title: input.title,
                folder_id: input.folder_id,
                content_json: input.content_json,
            },
            outline_kind,
        )
        .await?;

    DocumentDetailDto::try_from(document)
}

/// 大纲列表：显式分类文档 + 角色设定绑定文档（category 由后端派生）。
#[tauri::command]
pub async fn documents_outline_list(
    state: State<'_, AppState>,
    input: DocumentWordTotalInputDto,
) -> Result<Vec<OutlineDocumentDto>, crate::error::AppError> {
    let items = DocumentService::new(&state.pool)
        .outline(&input.work_id)
        .await?;

    Ok(items.into_iter().map(OutlineDocumentDto::from).collect())
}

#[tauri::command]
pub async fn documents_get(
    state: State<'_, AppState>,
    id: String,
) -> Result<DocumentDetailDto, crate::error::AppError> {
    let document = DocumentService::new(&state.pool).get(&id).await?;
    DocumentDetailDto::try_from(document)
}

#[tauri::command]
pub async fn documents_update(
    state: State<'_, AppState>,
    input: UpdateDocumentInputDto,
) -> Result<DocumentDetailDto, crate::error::AppError> {
    let document = DocumentService::new(&state.pool)
        .update(UpdateDocumentInput {
            id: input.id,
            base_revision: input.base_revision,
            content_json: input.content_json,
        })
        .await?;

    DocumentDetailDto::try_from(document)
}

#[tauri::command]
pub async fn documents_rename(
    state: State<'_, AppState>,
    input: RenameDocumentInputDto,
) -> Result<DocumentSummaryDto, crate::error::AppError> {
    let summary = DocumentService::new(&state.pool)
        .rename(RenameDocumentInput {
            id: input.id,
            title: input.title,
        })
        .await?;

    Ok(DocumentSummaryDto::from(summary))
}

#[tauri::command]
pub async fn documents_move(
    state: State<'_, AppState>,
    input: MoveDocumentInputDto,
) -> Result<DocumentSummaryDto, crate::error::AppError> {
    let summary = DocumentService::new(&state.pool)
        .move_to_folder(MoveDocumentInput {
            id: input.id,
            folder_id: input.folder_id,
        })
        .await?;

    Ok(DocumentSummaryDto::from(summary))
}

#[tauri::command]
pub async fn documents_reorder(
    state: State<'_, AppState>,
    input: ReorderDocumentsInputDto,
) -> Result<(), crate::error::AppError> {
    DocumentService::new(&state.pool)
        .reorder(ReorderDocumentsInput {
            work_id: input.work_id,
            ordered_ids: input.ordered_ids,
        })
        .await
}

#[tauri::command]
pub async fn documents_delete(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    DocumentService::new(&state.pool).delete(&id).await
}

#[tauri::command]
pub async fn documents_restore(
    state: State<'_, AppState>,
    id: String,
) -> Result<DocumentDetailDto, crate::error::AppError> {
    let document = DocumentService::new(&state.pool).restore(&id).await?;
    DocumentDetailDto::try_from(document)
}

#[tauri::command]
pub async fn documents_purge(
    state: State<'_, AppState>,
    id: String,
) -> Result<(), crate::error::AppError> {
    DocumentService::new(&state.pool)
        .purge(&id, &state.storage)
        .await
}

#[tauri::command]
pub async fn documents_create_version(
    state: State<'_, AppState>,
    input: CreateDocumentVersionInputDto,
) -> Result<DocumentVersionSummaryDto, crate::error::AppError> {
    let version = DocumentVersionService::new(&state.pool)
        .create_manual(CreateManualVersionInput {
            document_id: input.id,
            base_revision: input.base_revision,
            change_summary: input.change_summary,
        })
        .await?;

    Ok(DocumentVersionSummaryDto::from(version))
}

#[tauri::command]
pub async fn documents_list_versions(
    state: State<'_, AppState>,
    document_id: String,
    limit: Option<u32>,
) -> Result<Vec<DocumentVersionSummaryDto>, crate::error::AppError> {
    let versions = DocumentVersionService::new(&state.pool)
        .list(&document_id, limit)
        .await?;

    Ok(versions
        .into_iter()
        .map(DocumentVersionSummaryDto::from)
        .collect())
}

#[tauri::command]
pub async fn documents_get_version(
    state: State<'_, AppState>,
    input: GetDocumentVersionInputDto,
) -> Result<DocumentVersionDetailDto, crate::error::AppError> {
    let version = DocumentVersionService::new(&state.pool)
        .get_detail(&input.document_id, &input.version_id)
        .await?;

    DocumentVersionDetailDto::try_from(version)
}

#[tauri::command]
pub async fn documents_history_stats(
    state: State<'_, AppState>,
    input: DocumentHistoryStatsInputDto,
) -> Result<DocumentHistoryStatsDto, crate::error::AppError> {
    let stats = DocumentHistoryService::new(&state.pool)
        .stats(input.document_id.as_deref())
        .await?;

    Ok(DocumentHistoryStatsDto::from(stats))
}

#[tauri::command]
pub async fn documents_history_cleanup(
    state: State<'_, AppState>,
    input: DocumentHistoryCleanupInputDto,
) -> Result<DocumentHistoryCleanupResultDto, crate::error::AppError> {
    let result = DocumentHistoryService::new(&state.pool)
        .cleanup(CleanupInput {
            scope: input.scope,
            document_id: input.document_id,
            older_than_days: input.older_than_days,
        })
        .await?;

    Ok(DocumentHistoryCleanupResultDto::from(result))
}

#[tauri::command]
pub async fn documents_restore_version(
    state: State<'_, AppState>,
    input: RestoreDocumentVersionInputDto,
) -> Result<DocumentDetailDto, crate::error::AppError> {
    let document = DocumentVersionService::new(&state.pool)
        .restore(RestoreVersionInput {
            document_id: input.id,
            version_id: input.version_id,
            base_revision: input.base_revision,
        })
        .await?;

    DocumentDetailDto::try_from(document)
}

#[tauri::command]
pub async fn documents_read_markdown(
    path: String,
) -> Result<MarkdownFileDto, crate::error::AppError> {
    let file = DocumentMarkdownService::read(&path)?;

    Ok(MarkdownFileDto {
        filename: file.filename,
        text: file.text,
    })
}

#[tauri::command]
pub async fn documents_read_text(path: String) -> Result<MarkdownFileDto, crate::error::AppError> {
    let file = DocumentMarkdownService::read_text(&path)?;

    Ok(MarkdownFileDto {
        filename: file.filename,
        text: file.text,
    })
}

#[tauri::command]
pub async fn documents_export_markdown(
    input: ExportMarkdownInputDto,
) -> Result<MarkdownExportResultDto, crate::error::AppError> {
    let result = DocumentMarkdownService::export(&input.path, &input.markdown)?;

    Ok(MarkdownExportResultDto {
        path: result.path,
        bytes: result.bytes,
    })
}

#[tauri::command]
pub async fn documents_export_text(
    input: ExportTextInputDto,
) -> Result<MarkdownExportResultDto, crate::error::AppError> {
    let result = DocumentMarkdownService::export_text(&input.path, &input.text)?;

    Ok(MarkdownExportResultDto {
        path: result.path,
        bytes: result.bytes,
    })
}

#[tauri::command]
pub async fn documents_export_docx(
    state: State<'_, AppState>,
    input: ExportDocxInputDto,
) -> Result<DocxExportResultDto, crate::error::AppError> {
    let result = DocumentExportService::new(&state.pool, &state.storage)
        .export_docx(ExportDocxInput {
            path: input.path,
            document_ids: input.document_ids,
            title: input.title,
            author: input.author,
            subtitle: input.subtitle,
            volume_titles: input.volume_titles,
            include_chapter_titles: input.include_chapter_titles,
            heading_offset: input.heading_offset,
            page_break_between: input.page_break_between,
            cover_page: input.cover_page,
            include_toc: input.include_toc,
            page_numbers: input.page_numbers,
            header_title: input.header_title,
            margin_twips: input.margin_twips,
            body_size_half_points: input.body_size_half_points,
            line_spacing: input.line_spacing,
        })
        .await?;

    Ok(DocxExportResultDto {
        path: result.path,
        bytes: result.bytes,
        chapters: result.chapters,
        warnings: result.warnings,
    })
}

#[tauri::command]
pub async fn documents_export_epub(
    state: State<'_, AppState>,
    input: ExportEpubInputDto,
) -> Result<EpubExportResultDto, crate::error::AppError> {
    let result = EpubExportService::new(&state.pool, &state.storage)
        .export(ExportEpubInput {
            path: input.path,
            document_ids: input.document_ids,
            title: input.title,
            author: input.author,
            volume_titles: input.volume_titles,
        })
        .await?;

    Ok(EpubExportResultDto {
        path: result.path,
        bytes: result.bytes,
        chapters: result.chapters,
        warnings: result.warnings,
    })
}

#[tauri::command]
pub async fn documents_export_markdown_folder(
    input: ExportMarkdownFolderInputDto,
) -> Result<MarkdownFolderExportResultDto, crate::error::AppError> {
    let files: Vec<MarkdownFolderFile> = input
        .files
        .into_iter()
        .map(|file| MarkdownFolderFile {
            filename: file.filename,
            markdown: file.markdown,
        })
        .collect();

    let result =
        DocumentMarkdownService::export_folder(&input.directory, &input.folder_name, &files)?;

    Ok(MarkdownFolderExportResultDto {
        directory: result.directory,
        files: result.files,
        bytes: result.bytes,
    })
}

#[tauri::command]
pub async fn documents_upload_asset(
    state: State<'_, AppState>,
    input: UploadDocumentAssetInputDto,
) -> Result<DocumentAssetDto, crate::error::AppError> {
    let asset = DocumentAssetService::new(&state.pool, &state.storage)
        .upload(UploadDocumentAssetInput {
            document_id: input.document_id,
            source_path: input.source_path,
        })
        .await?;

    Ok(DocumentAssetDto::from(asset))
}

#[tauri::command]
pub async fn documents_snapshot(
    state: State<'_, AppState>,
    input: DocumentSnapshotInputDto,
) -> Result<DocumentSnapshotResultDto, crate::error::AppError> {
    let result = DocumentSnapshotService::new(&state.pool, &state.storage)
        .snapshot(DocumentSnapshotInput {
            document_id: input.id,
            force: input.force,
            min_interval_seconds: input.min_interval_seconds,
            retention: input.retention,
        })
        .await?;

    Ok(DocumentSnapshotResultDto::from(result))
}
