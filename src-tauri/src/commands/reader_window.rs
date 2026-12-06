use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::app::state::AppState;
use crate::dto::reader_window::ReaderWindowOpenedDto;
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;

const READER_WINDOW_PREFIX: &str = "reader-";
const COMPANION_WINDOW_LABEL: &str = "reader-float";
const MAX_READER_WINDOWS: usize = 3;
const MAX_ID_CHARS: usize = 64;
const MAX_LOCATOR_CHARS: usize = 8_192;

#[derive(Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct CompanionNavigatePayload {
    book_id: String,
    locator_json: Option<String>,
}

#[tauri::command]
pub async fn reader_window_open(
    app: AppHandle,
    state: State<'_, AppState>,
    book_id: String,
    locator_json: Option<String>,
    companion: Option<bool>,
) -> Result<ReaderWindowOpenedDto, AppError> {
    let id = normalize_book_id(&book_id)?;

    if BookRepository::new(&state.pool).get(id).await?.is_none() {
        return Err(AppError::business(
            "READER_WINDOW_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
    }

    if companion.unwrap_or(false) {
        return open_companion(&app, id, locator_json);
    }

    let label = format!("{READER_WINDOW_PREFIX}{id}");

    if let Some(existing) = app.get_webview_window(&label) {
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(ReaderWindowOpenedDto {
            label,
            created: false,
        });
    }

    let open_count = app
        .webview_windows()
        .keys()
        .filter(|key| {
            key.starts_with(READER_WINDOW_PREFIX) && key.as_str() != COMPANION_WINDOW_LABEL
        })
        .count();

    if open_count >= MAX_READER_WINDOWS {
        return Err(AppError::business(
            "READER_WINDOW_LIMIT",
            format!("最多同时打开 {MAX_READER_WINDOWS} 个独立阅读窗"),
        ));
    }

    let url = reader_url(id, locator_json.as_deref(), false)?;
    let mut builder = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(PathBuf::from(url)))
        .title("观澜 · 阅读")
        .inner_size(920.0, 720.0)
        .min_inner_size(520.0, 400.0)
        .resizable(true)
        .center();

    builder = apply_browser_args(&app, builder);
    builder.build().map_err(create_failed)?;

    Ok(ReaderWindowOpenedDto {
        label,
        created: true,
    })
}

fn open_companion(
    app: &AppHandle,
    book_id: &str,
    locator_json: Option<String>,
) -> Result<ReaderWindowOpenedDto, AppError> {
    if let Some(existing) = app.get_webview_window(COMPANION_WINDOW_LABEL) {
        let _ = existing.emit(
            "reader-companion-navigate",
            CompanionNavigatePayload {
                book_id: book_id.to_string(),
                locator_json,
            },
        );
        let _ = existing.show();
        let _ = existing.set_focus();
        return Ok(ReaderWindowOpenedDto {
            label: COMPANION_WINDOW_LABEL.to_string(),
            created: false,
        });
    }

    let url = reader_url(book_id, locator_json.as_deref(), true)?;
    let mut builder = WebviewWindowBuilder::new(
        app,
        COMPANION_WINDOW_LABEL,
        WebviewUrl::App(PathBuf::from(url)),
    )
    .title("观澜 · 伴读")
    .inner_size(480.0, 360.0)
    .min_inner_size(320.0, 240.0)
    .resizable(true)
    .decorations(false)
    .always_on_top(true)
    .skip_taskbar(true)
    .center();

    builder = apply_browser_args(app, builder);
    builder.build().map_err(create_failed)?;

    Ok(ReaderWindowOpenedDto {
        label: COMPANION_WINDOW_LABEL.to_string(),
        created: true,
    })
}

fn apply_browser_args<'a>(
    app: &'a AppHandle,
    builder: WebviewWindowBuilder<'a, tauri::Wry, AppHandle>,
) -> WebviewWindowBuilder<'a, tauri::Wry, AppHandle> {
    // 新窗口必须与主窗使用同一套 WebView2 参数，否则同一数据目录会创建失败。
    if let Some(args) = app
        .config()
        .app
        .windows
        .first()
        .and_then(|window| window.additional_browser_args.clone())
    {
        return builder.additional_browser_args(&args);
    }

    builder
}

fn reader_url(
    book_id: &str,
    locator_json: Option<&str>,
    companion: bool,
) -> Result<String, AppError> {
    let mut query = String::from("detached=1");

    if companion {
        query.push_str("&companion=1");
    }

    if let Some(locator) = locator_json
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if locator.chars().count() > MAX_LOCATOR_CHARS {
            return Err(invalid("阅读位置过长"));
        }

        query.push_str("&locator=");
        query.push_str(&encode_query_value(locator));
    }

    Ok(format!("index.html#/read/{book_id}?{query}"))
}

fn create_failed(error: tauri::Error) -> AppError {
    AppError::business(
        "READER_WINDOW_CREATE_FAILED",
        format!("创建阅读窗口失败：{error}"),
    )
}

fn normalize_book_id(book_id: &str) -> Result<&str, AppError> {
    let id = book_id.trim();

    if id.is_empty()
        || id.chars().count() > MAX_ID_CHARS
        || !id
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || character == '-')
    {
        return Err(invalid("书籍 ID 无效"));
    }

    Ok(id)
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("READER_WINDOW_INVALID_INPUT", message)
}

fn encode_query_value(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());

    for byte in value.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(*byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }

    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_locator_for_query_string() {
        assert_eq!(
            encode_query_value(r#"{"type":"text","chapter":1,"offset":1132}"#),
            "%7B%22type%22%3A%22text%22%2C%22chapter%22%3A1%2C%22offset%22%3A1132%7D"
        );
    }

    #[test]
    fn builds_reader_and_companion_urls() {
        assert_eq!(
            reader_url("book-1", None, false).expect("reader"),
            "index.html#/read/book-1?detached=1"
        );
        assert_eq!(
            reader_url("book-1", Some(r#"{"a":1}"#), true).expect("companion"),
            "index.html#/read/book-1?detached=1&companion=1&locator=%7B%22a%22%3A1%7D"
        );
    }

    #[test]
    fn normalizes_and_rejects_book_ids() {
        assert_eq!(normalize_book_id(" abc-123 ").expect("valid"), "abc-123");
        assert!(normalize_book_id("").is_err());
        assert!(normalize_book_id("../escape").is_err());
        assert!(normalize_book_id("中文").is_err());
    }
}
