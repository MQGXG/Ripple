use std::path::Path;

use tauri::{AppHandle, Emitter, State};
use uuid::Uuid;

use crate::app::state::AppState;
use crate::application::book_covers::BookCoverService;
use crate::application::book_deletion::BookDeletionService;
use crate::application::books::{BookMetadataUpdate, BookService};
use crate::application::import::{BookImportService, ImportProgress};
use crate::application::tasks::task::TaskSnapshot;
use crate::dto::book::{
    BookChapterDto, BookDetailDto, BookFileDto, BookImportResultDto, BookSummaryDto,
    BookUpdateInput,
};
use crate::error::AppError;
use crate::events::task::{TaskCompletedEvent, TaskFailedEvent, TaskProgressEvent};
use crate::events::{TASK_COMPLETED, TASK_FAILED, TASK_PROGRESS};

const KIND_BOOK_IMPORT: &str = "book_import";

const MAX_ID_CHARS: usize = 64;
const MAX_TITLE_CHARS: usize = 500;
const MAX_SUBTITLE_CHARS: usize = 500;
const MAX_AUTHORS: usize = 20;
const MAX_AUTHOR_CHARS: usize = 200;
const MAX_PUBLISHER_CHARS: usize = 200;
const MAX_DATE_CHARS: usize = 32;
const MAX_LANGUAGE_CHARS: usize = 35;
const MAX_DESCRIPTION_CHARS: usize = 20_000;
const MAX_PATH_CHARS: usize = 1024;

#[tauri::command]
pub async fn books_list(state: State<'_, AppState>) -> Result<Vec<BookSummaryDto>, AppError> {
    let service = BookService::new(&state.pool);
    let books = service.list_entries(500).await?;

    Ok(books.into_iter().map(BookSummaryDto::from).collect())
}

#[tauri::command]
pub async fn books_import(
    app: AppHandle,
    state: State<'_, AppState>,
    path: String,
) -> Result<BookImportResultDto, AppError> {
    validate_import_path(&path)?;

    let task_id = Uuid::new_v4().to_string();
    state.tasks.insert(TaskSnapshot::new(
        task_id.clone(),
        KIND_BOOK_IMPORT,
        Some(100),
    ));

    let result = {
        let reporter = |progress: ImportProgress| {
            state
                .tasks
                .update_progress(&task_id, progress.processed, progress.total);

            let _ = app.emit(
                TASK_PROGRESS,
                TaskProgressEvent {
                    task_id: task_id.clone(),
                    kind: KIND_BOOK_IMPORT.to_string(),
                    processed: progress.processed,
                    total: progress.total,
                    message: progress.message,
                },
            );
        };

        BookImportService::new(&state.pool, &state.storage)
            .import(Path::new(path.trim()), &reporter)
            .await
    };

    match result {
        Ok(book) => {
            state.tasks.complete(&task_id);
            let _ = app.emit(
                TASK_COMPLETED,
                TaskCompletedEvent {
                    task_id: task_id.clone(),
                    kind: KIND_BOOK_IMPORT.to_string(),
                },
            );

            Ok(BookImportResultDto {
                task_id,
                book: BookDetailDto::from(book),
            })
        }
        Err(error) => {
            state.tasks.fail(&task_id, error.to_string());
            let _ = app.emit(
                TASK_FAILED,
                TaskFailedEvent {
                    task_id,
                    kind: KIND_BOOK_IMPORT.to_string(),
                    code: error.code().to_string(),
                    message: error.to_string(),
                },
            );

            Err(error)
        }
    }
}

#[tauri::command]
pub async fn books_get(state: State<'_, AppState>, id: String) -> Result<BookDetailDto, AppError> {
    validate_id(&id)?;
    let book = BookService::new(&state.pool).get(id.trim()).await?;

    Ok(BookDetailDto::from(book))
}

#[tauri::command]
pub async fn books_get_chapters(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<BookChapterDto>, AppError> {
    validate_id(&id)?;
    let chapters = BookService::new(&state.pool)
        .list_chapters(id.trim())
        .await?;

    Ok(chapters.into_iter().map(BookChapterDto::from).collect())
}

#[tauri::command]
pub async fn books_get_files(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<BookFileDto>, AppError> {
    validate_id(&id)?;
    let files = BookService::new(&state.pool).list_files(id.trim()).await?;

    Ok(files.into_iter().map(BookFileDto::from).collect())
}

#[tauri::command]
pub async fn books_update(
    state: State<'_, AppState>,
    input: BookUpdateInput,
) -> Result<BookDetailDto, AppError> {
    validate_id(&input.id)?;

    let update = BookMetadataUpdate {
        id: input.id.trim().to_string(),
        title: normalize_title(input.title)?,
        subtitle: normalize_optional(input.subtitle, MAX_SUBTITLE_CHARS, "副标题")?,
        authors: normalize_authors(input.authors)?,
        publisher: normalize_optional(input.publisher, MAX_PUBLISHER_CHARS, "出版社")?,
        published_at: normalize_optional(input.published_at, MAX_DATE_CHARS, "出版时间")?,
        language: normalize_optional(input.language, MAX_LANGUAGE_CHARS, "语言")?,
        description: normalize_optional(input.description, MAX_DESCRIPTION_CHARS, "简介")?,
        cover_path: normalize_cover_path(input.cover_path)?,
        is_favorite: input.is_favorite,
    };

    let book = BookService::new(&state.pool)
        .update_metadata(update)
        .await?;

    Ok(BookDetailDto::from(book))
}

#[tauri::command]
pub async fn books_delete(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    validate_id(&id)?;
    BookDeletionService::new(&state.pool, &state.storage)
        .delete(id.trim())
        .await
}

#[tauri::command]
pub async fn books_set_cover(
    state: State<'_, AppState>,
    id: String,
    path: String,
) -> Result<BookDetailDto, AppError> {
    validate_id(&id)?;
    let book = BookCoverService::new(&state.pool, &state.storage)
        .set(id.trim(), &path)
        .await?;

    Ok(BookDetailDto::from(book))
}

#[tauri::command]
pub async fn books_clear_cover(
    state: State<'_, AppState>,
    id: String,
) -> Result<BookDetailDto, AppError> {
    validate_id(&id)?;
    let book = BookCoverService::new(&state.pool, &state.storage)
        .clear(id.trim())
        .await?;

    Ok(BookDetailDto::from(book))
}

fn invalid_input(message: impl Into<String>) -> AppError {
    AppError::business("BOOK_INVALID_INPUT", message)
}

fn validate_id(id: &str) -> Result<(), AppError> {
    let id = id.trim();

    if id.is_empty() {
        return Err(invalid_input("书籍 ID 不能为空"));
    }

    if id.chars().count() > MAX_ID_CHARS {
        return Err(invalid_input(format!("书籍 ID 超过 {MAX_ID_CHARS} 个字符")));
    }

    Ok(())
}

fn validate_import_path(path: &str) -> Result<(), AppError> {
    let path = path.trim();

    if path.is_empty() {
        return Err(invalid_input("导入路径不能为空"));
    }

    if path.chars().count() > 4096 {
        return Err(invalid_input("导入路径过长"));
    }

    if path.contains('\0') {
        return Err(invalid_input("导入路径包含非法字符"));
    }

    Ok(())
}

fn normalize_title(title: String) -> Result<String, AppError> {
    let title = title.trim();

    if title.is_empty() {
        return Err(invalid_input("书名不能为空"));
    }

    if title.chars().count() > MAX_TITLE_CHARS {
        return Err(invalid_input(format!("书名超过 {MAX_TITLE_CHARS} 个字符")));
    }

    Ok(title.to_string())
}

fn normalize_optional(
    value: Option<String>,
    max_chars: usize,
    field: &str,
) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };

    let value = value.trim();

    if value.is_empty() {
        return Ok(None);
    }

    if value.chars().count() > max_chars {
        return Err(invalid_input(format!("{field}超过 {max_chars} 个字符")));
    }

    Ok(Some(value.to_string()))
}

fn normalize_authors(authors: Vec<String>) -> Result<Vec<String>, AppError> {
    if authors.len() > MAX_AUTHORS {
        return Err(invalid_input(format!("作者数量超过 {MAX_AUTHORS} 个")));
    }

    let mut normalized = Vec::new();

    for author in authors {
        let author = author.trim();

        if author.is_empty() {
            continue;
        }

        if author.chars().count() > MAX_AUTHOR_CHARS {
            return Err(invalid_input(format!(
                "作者名超过 {MAX_AUTHOR_CHARS} 个字符"
            )));
        }

        if !normalized.iter().any(|existing| existing == author) {
            normalized.push(author.to_string());
        }
    }

    Ok(normalized)
}

fn normalize_cover_path(value: Option<String>) -> Result<Option<String>, AppError> {
    let value = normalize_optional(value, MAX_PATH_CHARS, "封面路径")?;

    if let Some(path) = &value {
        let is_absolute = std::path::Path::new(path).is_absolute();
        let has_drive_prefix = path.chars().nth(1) == Some(':');
        let has_parent = path.split(['/', '\\']).any(|part| part == "..");

        if is_absolute || has_drive_prefix || has_parent {
            return Err(invalid_input("封面路径必须是资料库内的相对路径"));
        }
    }

    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_blank_title() {
        assert!(normalize_title("   ".to_string()).is_err());
    }

    #[test]
    fn trims_and_deduplicates_authors() {
        let authors = normalize_authors(vec![
            " 张三 ".to_string(),
            "张三".to_string(),
            "".to_string(),
            "李四".to_string(),
        ])
        .expect("authors should normalize");

        assert_eq!(authors, vec!["张三".to_string(), "李四".to_string()]);
    }

    #[test]
    fn rejects_cover_path_escape() {
        assert!(normalize_cover_path(Some("../cover.png".to_string())).is_err());
        assert!(normalize_cover_path(Some("C:\\cover.png".to_string())).is_err());
        assert_eq!(
            normalize_cover_path(Some("covers/cover.png".to_string())).expect("valid"),
            Some("covers/cover.png".to_string())
        );
    }

    #[test]
    fn empty_optional_becomes_none() {
        assert_eq!(
            normalize_optional(Some("  ".to_string()), 10, "字段").expect("valid"),
            None
        );
    }
}
