use tauri::http::{Request, Response, StatusCode};
use tauri::Manager;

use super::filesystem::layout::resolve_within;

pub const ASSET_PROTOCOL: &str = "asset";

/// 处理 `asset://` / `http://asset.localhost/` 请求。
///
/// 只允许读取资料库 `library/` 内的文件；路径越界返回 403。
/// M2 会补 URL 解码、缓存头与流式读取。
pub fn handle_asset_request<R: tauri::Runtime>(
    ctx: tauri::UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let relative = request.uri().path().trim_start_matches('/');

    let library = match ctx.app_handle().path().app_data_dir() {
        Ok(dir) => dir.join("library"),
        Err(error) => {
            return error_response(StatusCode::INTERNAL_SERVER_ERROR, &error.to_string());
        }
    };

    let target = match resolve_within(&library, relative) {
        Ok(path) => path,
        Err(_) => return error_response(StatusCode::FORBIDDEN, "path escape"),
    };

    match std::fs::read(&target) {
        Ok(bytes) => Response::builder()
            .status(StatusCode::OK)
            .header("Content-Type", content_type(&target))
            .body(bytes)
            .unwrap_or_else(|_| {
                error_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "failed to build response",
                )
            }),
        Err(_) => error_response(StatusCode::NOT_FOUND, "file not found"),
    }
}

fn content_type(path: &std::path::Path) -> &'static str {
    let extension = path
        .extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    match extension.as_str() {
        "epub" => "application/epub+zip",
        "pdf" => "application/pdf",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "webp" => "image/webp",
        "css" => "text/css",
        "html" | "xhtml" => "application/xhtml+xml",
        "js" => "text/javascript",
        "json" => "application/json",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        _ => "application/octet-stream",
    }
}

fn error_response(status: StatusCode, message: &str) -> Response<Vec<u8>> {
    Response::builder()
        .status(status)
        .header("Content-Type", "text/plain; charset=utf-8")
        .body(message.as_bytes().to_vec())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}
