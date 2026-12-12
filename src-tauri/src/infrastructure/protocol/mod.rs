use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use tauri::http::response::Builder;
use tauri::http::{header, Request, Response, StatusCode};
use tauri::Manager;

use super::filesystem::layout::resolve_within;

pub const ASSET_PROTOCOL: &str = "asset";

const CACHE_CONTROL: &str = "no-cache";
const EXPOSE_HEADERS: &str = "Content-Length, Content-Range, Accept-Ranges";

/// 处理 `asset://` / `http://asset.localhost/` 请求。
///
/// 只允许读取资料库 `library/` 内的文件；路径越界返回 403。
pub fn handle_asset_request<R: tauri::Runtime>(
    ctx: tauri::UriSchemeContext<'_, R>,
    request: Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let origin = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok());

    let library = match ctx.app_handle().path().app_data_dir() {
        Ok(dir) => dir.join("library"),
        Err(error) => {
            return error_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                &error.to_string(),
                origin,
            );
        }
    };

    let range = request
        .headers()
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok());

    serve_asset(
        &library,
        request.method().as_str(),
        request.uri().path(),
        range,
        origin,
    )
}

/// 协议核心：与 Tauri 解耦，便于用临时目录做单元测试。
///
/// - `raw_path` 是 URI 的原始 path，可能含百分号编码。
/// - 先解码，再交给 `resolve_within` 拒绝绝对路径、`..` 与盘符。
/// - 支持单段 `Range`，供 PDF.js 分块读取。
pub fn serve_asset(
    root: &Path,
    method: &str,
    raw_path: &str,
    range: Option<&str>,
    origin: Option<&str>,
) -> Response<Vec<u8>> {
    if method.eq_ignore_ascii_case("OPTIONS") {
        return with_cors(Response::builder(), origin)
            .status(StatusCode::NO_CONTENT)
            .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, HEAD, OPTIONS")
            .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "Range")
            .body(Vec::new())
            .unwrap_or_else(|_| Response::new(Vec::new()));
    }

    let decoded = match percent_decode(raw_path) {
        Some(value) => value,
        None => return error_response(StatusCode::BAD_REQUEST, "invalid path encoding", origin),
    };

    let relative = decoded.trim_start_matches('/');

    if relative.is_empty() || relative.contains('\0') {
        return error_response(StatusCode::NOT_FOUND, "file not found", origin);
    }

    let target = match resolve_within(root, relative) {
        Ok(path) => path,
        Err(_) => return error_response(StatusCode::FORBIDDEN, "path escape", origin),
    };

    let metadata = match std::fs::metadata(&target) {
        Ok(metadata) if metadata.is_file() => metadata,
        _ => return error_response(StatusCode::NOT_FOUND, "file not found", origin),
    };

    let length = metadata.len();
    let content_type = content_type(&target);
    let is_head = method.eq_ignore_ascii_case("HEAD");

    match range.map(|spec| parse_range(spec, length)) {
        Some(RangeOutcome::Partial(start, end)) => {
            let body = if is_head {
                Vec::new()
            } else {
                match read_range(&target, start, end) {
                    Ok(bytes) => bytes,
                    Err(error) => {
                        return error_response(
                            StatusCode::INTERNAL_SERVER_ERROR,
                            &error.to_string(),
                            origin,
                        );
                    }
                }
            };

            with_cors(Response::builder(), origin)
                .status(StatusCode::PARTIAL_CONTENT)
                .header(header::CONTENT_TYPE, content_type)
                .header(header::CONTENT_LENGTH, (end - start + 1).to_string())
                .header(
                    header::CONTENT_RANGE,
                    format!("bytes {start}-{end}/{length}"),
                )
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::CACHE_CONTROL, CACHE_CONTROL)
                .body(body)
                .unwrap_or_else(|_| {
                    error_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "failed to build response",
                        origin,
                    )
                })
        }
        Some(RangeOutcome::Unsatisfiable) => with_cors(Response::builder(), origin)
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::CONTENT_RANGE, format!("bytes */{length}"))
            .header(header::ACCEPT_RANGES, "bytes")
            .body(b"range not satisfiable".to_vec())
            .unwrap_or_else(|_| {
                error_response(
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "failed to build response",
                    origin,
                )
            }),
        Some(RangeOutcome::Full) | None => {
            let body = if is_head {
                Vec::new()
            } else {
                match std::fs::read(&target) {
                    Ok(bytes) => bytes,
                    Err(_) => {
                        return error_response(StatusCode::NOT_FOUND, "file not found", origin)
                    }
                }
            };

            with_cors(Response::builder(), origin)
                .status(StatusCode::OK)
                .header(header::CONTENT_TYPE, content_type)
                .header(header::CONTENT_LENGTH, length.to_string())
                .header(header::ACCEPT_RANGES, "bytes")
                .header(header::CACHE_CONTROL, CACHE_CONTROL)
                .body(body)
                .unwrap_or_else(|_| {
                    error_response(
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "failed to build response",
                        origin,
                    )
                })
        }
    }
}

enum RangeOutcome {
    Full,
    Partial(u64, u64),
    Unsatisfiable,
}

/// 只处理单段 `Range`。多段或语法不合法时退回完整响应，符合 HTTP 语义。
fn parse_range(spec: &str, length: u64) -> RangeOutcome {
    let Some(spec) = spec.trim().strip_prefix("bytes=") else {
        return RangeOutcome::Full;
    };

    if spec.contains(',') {
        return RangeOutcome::Full;
    }

    let Some((start, end)) = spec.split_once('-') else {
        return RangeOutcome::Full;
    };

    let start = start.trim();
    let end = end.trim();

    if length == 0 {
        return RangeOutcome::Unsatisfiable;
    }

    if start.is_empty() {
        let Ok(suffix) = end.parse::<u64>() else {
            return RangeOutcome::Full;
        };

        if suffix == 0 {
            return RangeOutcome::Unsatisfiable;
        }

        let start = length.saturating_sub(suffix);
        return RangeOutcome::Partial(start, length - 1);
    }

    let Ok(start) = start.parse::<u64>() else {
        return RangeOutcome::Full;
    };

    if start >= length {
        return RangeOutcome::Unsatisfiable;
    }

    let end = if end.is_empty() {
        length - 1
    } else {
        match end.parse::<u64>() {
            Ok(end) if end >= start => end.min(length - 1),
            _ => return RangeOutcome::Full,
        }
    };

    RangeOutcome::Partial(start, end)
}

fn read_range(path: &Path, start: u64, end: u64) -> std::io::Result<Vec<u8>> {
    let mut file = File::open(path)?;
    file.seek(SeekFrom::Start(start))?;

    let length = (end - start + 1) as usize;
    let mut buffer = vec![0u8; length];
    file.read_exact(&mut buffer)?;

    Ok(buffer)
}

/// 百分号解码；失败表示非法编码，交由调用方返回 400。
fn percent_decode(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut decoded = Vec::with_capacity(bytes.len());
    let mut index = 0;

    while index < bytes.len() {
        if bytes[index] == b'%' {
            if index + 2 >= bytes.len() {
                return None;
            }

            let high = hex_value(bytes[index + 1])?;
            let low = hex_value(bytes[index + 2])?;
            decoded.push((high << 4) | low);
            index += 3;
        } else {
            decoded.push(bytes[index]);
            index += 1;
        }
    }

    String::from_utf8(decoded).ok()
}

fn hex_value(byte: u8) -> Option<u8> {
    match byte {
        b'0'..=b'9' => Some(byte - b'0'),
        b'a'..=b'f' => Some(byte - b'a' + 10),
        b'A'..=b'F' => Some(byte - b'A' + 10),
        _ => None,
    }
}

fn content_type(path: &Path) -> &'static str {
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
        "svg" => "image/svg+xml",
        "css" => "text/css; charset=utf-8",
        "html" | "xhtml" => "application/xhtml+xml",
        "xml" => "application/xml",
        "ncx" => "application/x-dtbncx+xml",
        "js" => "text/javascript; charset=utf-8",
        "json" => "application/json",
        "txt" => "text/plain; charset=utf-8",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "wav" => "audio/wav",
        "mp3" => "audio/mpeg",
        "ogg" => "audio/ogg",
        "opus" => "audio/ogg",
        _ => "application/octet-stream",
    }
}

/// 只允许 Tauri 自身与本地开发服务器读取资产，避免向任意来源开放 `*`。
const ALLOWED_ORIGINS: [&str; 5] = [
    "http://localhost:1420",
    "http://127.0.0.1:1420",
    "http://tauri.localhost",
    "https://tauri.localhost",
    "tauri://localhost",
];

fn allowed_origin(origin: Option<&str>) -> Option<&str> {
    let origin = origin?;

    ALLOWED_ORIGINS
        .iter()
        .copied()
        .find(|allowed| allowed.eq_ignore_ascii_case(origin))
}

fn with_cors(builder: Builder, origin: Option<&str>) -> Builder {
    let builder = builder.header(header::ACCESS_CONTROL_EXPOSE_HEADERS, EXPOSE_HEADERS);

    match allowed_origin(origin) {
        Some(allowed) => builder.header(header::ACCESS_CONTROL_ALLOW_ORIGIN, allowed),
        None => builder,
    }
}

fn error_response(status: StatusCode, message: &str, origin: Option<&str>) -> Response<Vec<u8>> {
    with_cors(Response::builder(), origin)
        .status(status)
        .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
        .body(message.as_bytes().to_vec())
        .unwrap_or_else(|_| Response::new(Vec::new()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_root() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("ripple-protocol-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&root).expect("temp root");
        root
    }

    fn write_file(root: &Path, name: &str, bytes: &[u8]) {
        let path = root.join(name);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("parent");
        }
        std::fs::write(path, bytes).expect("write");
    }

    fn body(response: &Response<Vec<u8>>) -> String {
        String::from_utf8(response.body().clone()).expect("utf8 body")
    }

    #[test]
    fn serves_audio_content_types() {
        let root = temp_root();
        let cases = [
            ("sounds/click.wav", "audio/wav"),
            ("sounds/click.mp3", "audio/mpeg"),
            ("sounds/click.ogg", "audio/ogg"),
        ];

        for (name, expected) in cases {
            write_file(&root, name, b"audio");
            let response = serve_asset(
                &root,
                "GET",
                &format!("/{name}"),
                None,
                Some("http://tauri.localhost"),
            );

            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(
                response.headers().get(header::CONTENT_TYPE).unwrap(),
                expected
            );
        }

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn serves_file_with_content_type() {
        let root = temp_root();
        write_file(&root, "books/hello.txt", b"hello world");

        let response = serve_asset(
            &root,
            "GET",
            "/books/hello.txt",
            None,
            Some("http://tauri.localhost"),
        );

        assert_eq!(response.status(), StatusCode::OK);
        assert_eq!(body(&response), "hello world");
        assert_eq!(
            response.headers().get(header::CONTENT_TYPE).unwrap(),
            "text/plain; charset=utf-8"
        );
        assert_eq!(
            response.headers().get(header::ACCEPT_RANGES).unwrap(),
            "bytes"
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn percent_decodes_spaces_and_unicode() {
        let root = temp_root();
        write_file(&root, "books/a b.epub", b"epub");
        write_file(&root, "books/书名.epub", b"zh");

        assert_eq!(
            serve_asset(
                &root,
                "GET",
                "/books/a%20b.epub",
                None,
                Some("http://tauri.localhost")
            )
            .status(),
            StatusCode::OK
        );
        assert_eq!(
            serve_asset(
                &root,
                "GET",
                "/books/%E4%B9%A6%E5%90%8D.epub",
                None,
                Some("http://tauri.localhost")
            )
            .status(),
            StatusCode::OK
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_parent_dir_and_encoded_traversal() {
        let root = temp_root();
        write_file(&root, "secret.txt", b"secret");

        assert_eq!(
            serve_asset(
                &root,
                "GET",
                "/../secret.txt",
                None,
                Some("http://tauri.localhost")
            )
            .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            serve_asset(
                &root,
                "GET",
                "/%2e%2e/secret.txt",
                None,
                Some("http://tauri.localhost")
            )
            .status(),
            StatusCode::FORBIDDEN
        );
        assert_eq!(
            serve_asset(
                &root,
                "GET",
                "/books/%2e%2e/%2e%2e/secret.txt",
                None,
                Some("http://tauri.localhost")
            )
            .status(),
            StatusCode::FORBIDDEN
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn rejects_invalid_encoding_and_missing_file() {
        let root = temp_root();

        assert_eq!(
            serve_asset(&root, "GET", "/bad%2", None, Some("http://tauri.localhost")).status(),
            StatusCode::BAD_REQUEST
        );
        assert_eq!(
            serve_asset(
                &root,
                "GET",
                "/missing.epub",
                None,
                Some("http://tauri.localhost")
            )
            .status(),
            StatusCode::NOT_FOUND
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn supports_single_range_requests() {
        let root = temp_root();
        write_file(&root, "sample.pdf", b"0123456789");

        let first = serve_asset(
            &root,
            "GET",
            "/sample.pdf",
            Some("bytes=0-3"),
            Some("http://tauri.localhost"),
        );
        assert_eq!(first.status(), StatusCode::PARTIAL_CONTENT);
        assert_eq!(body(&first), "0123");
        assert_eq!(
            first.headers().get(header::CONTENT_RANGE).unwrap(),
            "bytes 0-3/10"
        );

        let open = serve_asset(
            &root,
            "GET",
            "/sample.pdf",
            Some("bytes=6-"),
            Some("http://tauri.localhost"),
        );
        assert_eq!(body(&open), "6789");

        let suffix = serve_asset(
            &root,
            "GET",
            "/sample.pdf",
            Some("bytes=-4"),
            Some("http://tauri.localhost"),
        );
        assert_eq!(body(&suffix), "6789");

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn unsatisfiable_range_returns_416() {
        let root = temp_root();
        write_file(&root, "sample.pdf", b"0123456789");

        let response = serve_asset(
            &root,
            "GET",
            "/sample.pdf",
            Some("bytes=99-"),
            Some("http://tauri.localhost"),
        );

        assert_eq!(response.status(), StatusCode::RANGE_NOT_SATISFIABLE);
        assert_eq!(
            response.headers().get(header::CONTENT_RANGE).unwrap(),
            "bytes */10"
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn head_request_has_headers_without_body() {
        let root = temp_root();
        write_file(&root, "sample.epub", b"epub-bytes");

        let response = serve_asset(
            &root,
            "HEAD",
            "/sample.epub",
            None,
            Some("http://tauri.localhost"),
        );

        assert_eq!(response.status(), StatusCode::OK);
        assert!(response.body().is_empty());
        assert_eq!(
            response.headers().get(header::CONTENT_LENGTH).unwrap(),
            "10"
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn adds_cors_headers_and_handles_preflight() {
        let root = temp_root();
        write_file(&root, "sample.epub", b"epub-bytes");

        let response = serve_asset(
            &root,
            "GET",
            "/sample.epub",
            None,
            Some("http://tauri.localhost"),
        );
        assert_eq!(
            response
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .unwrap(),
            "http://tauri.localhost"
        );
        assert!(response
            .headers()
            .get(header::ACCESS_CONTROL_EXPOSE_HEADERS)
            .unwrap()
            .to_str()
            .unwrap()
            .contains("Content-Range"));

        let preflight = serve_asset(
            &root,
            "OPTIONS",
            "/sample.epub",
            None,
            Some("http://tauri.localhost"),
        );
        assert_eq!(preflight.status(), StatusCode::NO_CONTENT);
        assert_eq!(
            preflight
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_METHODS)
                .unwrap(),
            "GET, HEAD, OPTIONS"
        );
        assert_eq!(
            preflight
                .headers()
                .get(header::ACCESS_CONTROL_ALLOW_HEADERS)
                .unwrap(),
            "Range"
        );

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn omits_cors_headers_for_unknown_origin() {
        let root = temp_root();
        write_file(&root, "sample.epub", b"epub-bytes");

        let response = serve_asset(
            &root,
            "GET",
            "/sample.epub",
            None,
            Some("https://evil.example"),
        );

        assert_eq!(response.status(), StatusCode::OK);
        assert!(response
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none());

        let _ = std::fs::remove_dir_all(root);
    }
}
