use tauri::State;

use crate::app::state::AppState;
use crate::application::annotations::{
    AnnotationService, CreateAnnotationInput, CreateHighlightInput, UpdateAnnotationInput,
    UpdateHighlightInput,
};
use crate::dto::annotation::{
    AnnotationDto, CreateAnnotationInputDto, CreateHighlightInputDto, HighlightDto,
    UpdateAnnotationInputDto, UpdateHighlightInputDto,
};
use crate::error::AppError;

const MAX_ID_CHARS: usize = 64;

#[tauri::command]
pub async fn highlights_list(
    state: State<'_, AppState>,
    book_id: String,
) -> Result<Vec<HighlightDto>, AppError> {
    validate_id(&book_id, "书籍 ID")?;

    let highlights = AnnotationService::new(&state.pool)
        .list(book_id.trim())
        .await?;

    Ok(highlights.into_iter().map(HighlightDto::from).collect())
}

#[tauri::command]
pub async fn highlights_create(
    state: State<'_, AppState>,
    input: CreateHighlightInputDto,
) -> Result<HighlightDto, AppError> {
    validate_id(&input.book_id, "书籍 ID")?;

    let highlight = AnnotationService::new(&state.pool)
        .create_highlight(CreateHighlightInput {
            book_id: input.book_id,
            locator_json: input.locator_json,
            selected_text: input.selected_text,
            color: input.color,
        })
        .await?;

    Ok(HighlightDto::from(highlight))
}

#[tauri::command]
pub async fn highlights_update(
    state: State<'_, AppState>,
    input: UpdateHighlightInputDto,
) -> Result<HighlightDto, AppError> {
    validate_id(&input.book_id, "书籍 ID")?;
    validate_id(&input.highlight_id, "高亮 ID")?;

    let highlight = AnnotationService::new(&state.pool)
        .update_highlight(UpdateHighlightInput {
            book_id: input.book_id,
            highlight_id: input.highlight_id,
            color: input.color,
        })
        .await?;

    Ok(HighlightDto::from(highlight))
}

#[tauri::command]
pub async fn highlights_delete(
    state: State<'_, AppState>,
    book_id: String,
    highlight_id: String,
) -> Result<(), AppError> {
    validate_id(&book_id, "书籍 ID")?;
    validate_id(&highlight_id, "高亮 ID")?;

    AnnotationService::new(&state.pool)
        .delete_highlight(book_id.trim(), highlight_id.trim())
        .await
}

#[tauri::command]
pub async fn annotations_create(
    state: State<'_, AppState>,
    input: CreateAnnotationInputDto,
) -> Result<AnnotationDto, AppError> {
    validate_id(&input.book_id, "书籍 ID")?;
    validate_id(&input.highlight_id, "高亮 ID")?;

    let annotation = AnnotationService::new(&state.pool)
        .create_annotation(CreateAnnotationInput {
            book_id: input.book_id,
            highlight_id: input.highlight_id,
            content: input.content,
        })
        .await?;

    Ok(AnnotationDto::from(annotation))
}

#[tauri::command]
pub async fn annotations_update(
    state: State<'_, AppState>,
    input: UpdateAnnotationInputDto,
) -> Result<AnnotationDto, AppError> {
    validate_id(&input.book_id, "书籍 ID")?;
    validate_id(&input.annotation_id, "批注 ID")?;

    let annotation = AnnotationService::new(&state.pool)
        .update_annotation(UpdateAnnotationInput {
            book_id: input.book_id,
            annotation_id: input.annotation_id,
            content: input.content,
        })
        .await?;

    Ok(AnnotationDto::from(annotation))
}

#[tauri::command]
pub async fn annotations_delete(
    state: State<'_, AppState>,
    book_id: String,
    annotation_id: String,
) -> Result<(), AppError> {
    validate_id(&book_id, "书籍 ID")?;
    validate_id(&annotation_id, "批注 ID")?;

    AnnotationService::new(&state.pool)
        .delete_annotation(book_id.trim(), annotation_id.trim())
        .await
}

fn validate_id(id: &str, field: &str) -> Result<(), AppError> {
    let id = id.trim();

    if id.is_empty() {
        return Err(AppError::business(
            "ANNOTATION_INVALID_INPUT",
            format!("{field} 不能为空"),
        ));
    }

    if id.chars().count() > MAX_ID_CHARS {
        return Err(AppError::business(
            "ANNOTATION_INVALID_INPUT",
            format!("{field} 过长"),
        ));
    }

    Ok(())
}
