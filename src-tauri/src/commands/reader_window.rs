use std::path::PathBuf;

use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::app::state::AppState;
use crate::dto::reader_window::ReaderWindowOpenedDto;
use crate::error::AppError;
use crate::infrastructure::database::repositories::book_repository::BookRepository;

const READER_WINDOW_PREFIX: &str = "reader-";
const MAX_READER_WINDOWS: usize = 3;
const MAX_ID_CHARS: usize = 64;
const MAX_LOCATOR_CHARS: usize = 8_192;

#[tauri::command]
pub async fn reader_window_open(
    app: AppHandle,
    state: State<'_, AppState>,
    book_id: String,
    locator_json: Option<String>,
) -> Result<ReaderWindowOpenedDto, AppError> {
    let id = normalize_book_id(&book_id)?;

    if BookRepository::new(&state.pool).get(id).await?.is_none() {
        return Err(AppError::business(
            "READER_WINDOW_BOOK_NOT_FOUND",
            "书籍不存在或已删除",
        ));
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
        .filter(|key| key.starts_with(READER_WINDOW_PREFIX))
        .count();

    if open_count >= MAX_READER_WINDOWS {
        return Err(AppError::business(
            "READER_WINDOW_LIMIT",
            format!("最多同时打开 {MAX_READER_WINDOWS} 个独立阅读窗"),
        ));
    }

    let mut query = String::from("detached=1");

    if let Some(locator) = locator_json
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if locator.chars().count() > MAX_LOCATOR_CHARS {
            return Err(invalid("阅读位置过长"));
        }

        query.push_str("&locator=");
        query.push_str(&encode_query_value(locator));
    }

    let url = format!("index.html#/read/{id}?{query}");
    let mut builder = WebviewWindowBuilder::new(&app, &label, WebviewUrl::App(PathBuf::from(url)))
        .title("观澜 · 阅读")
        .inner_size(920.0, 720.0)
        .min_inner_size(520.0, 400.0)
        .resizable(true)
        .center();

    // 新窗口必须与主窗使用同一套 WebView2 参数，否则同一数据目录会创建失败。
    if let Some(args) = app
        .config()
        .app
        .windows
        .first()
        .and_then(|window| window.additional_browser_args.clone())
    {
        builder = builder.additional_browser_args(&args);
    }

    builder.build().map_err(|error| {
        AppError::business(
            "READER_WINDOW_CREATE_FAILED",
            format!("创建阅读窗口失败：{error}"),
        )
    })?;

    Ok(ReaderWindowOpenedDto {
        label,
        created: true,
    })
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
    fn normalizes_and_rejects_book_ids() {
        assert_eq!(normalize_book_id(" abc-123 ").expect("valid"), "abc-123");
        assert!(normalize_book_id("").is_err());
        assert!(normalize_book_id("../escape").is_err());
        assert!(normalize_book_id("中文").is_err());
    }
}
