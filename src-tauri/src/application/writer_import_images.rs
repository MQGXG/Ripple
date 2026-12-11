//! DOCX 导入图片：占位符检测、媒体文件写入资料库与 document_assets 登记。

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

use serde_json::Value;
use uuid::Uuid;

use crate::domain::document::DocumentAsset;
use crate::error::AppError;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;
use crate::infrastructure::parsers::docx::{
    extract_docx_images, ImportedDocxImage, DOCX_IMAGE_PLACEHOLDER_PREFIX,
};

const MAX_SOURCE_BYTES: u64 = 50 * 1024 * 1024;

fn import_error(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_IMPORT_FAILED", message)
}

fn extension_of(path: &std::path::Path) -> String {
    path.extension()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
}

pub(super) fn contains_image_placeholder(value: &Value) -> bool {
    match value {
        Value::Object(map) => {
            if map.get("type").and_then(Value::as_str) == Some("image") {
                if let Some(src) = map
                    .get("attrs")
                    .and_then(|attrs| attrs.get("src"))
                    .and_then(Value::as_str)
                {
                    if placeholder_id(src).is_some() {
                        return true;
                    }
                }
            }

            map.values().any(contains_image_placeholder)
        }
        Value::Array(items) => items.iter().any(contains_image_placeholder),
        _ => false,
    }
}

pub(super) fn load_images(
    source_path: Option<&str>,
) -> Result<HashMap<String, ImportedDocxImage>, AppError> {
    let path = source_path
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or_else(|| import_error("导入 DOCX 图片缺少源文件路径"))?;
    let target = std::path::Path::new(path);

    if extension_of(target) != "docx" {
        return Err(import_error("图片导入需要 DOCX 源文件"));
    }

    let metadata = std::fs::metadata(target)?;

    if metadata.len() > MAX_SOURCE_BYTES {
        return Err(import_error("DOCX 文件超过 50 MB 的导入上限"));
    }

    extract_docx_images(target)
}

pub(super) fn replace_images(
    content: &mut Value,
    document_id: &str,
    images: &HashMap<String, ImportedDocxImage>,
    storage: &StorageLayout,
    now: &str,
    created_files: &mut Vec<PathBuf>,
) -> Result<Vec<DocumentAsset>, AppError> {
    let mut assets = Vec::new();
    let mut seen = HashSet::new();

    replace_in_value(
        content,
        document_id,
        images,
        storage,
        now,
        created_files,
        &mut seen,
        &mut assets,
    )?;

    Ok(assets)
}

pub(super) fn cleanup_created_files(paths: &[PathBuf]) {
    for path in paths {
        let _ = std::fs::remove_file(path);
    }
}

#[allow(clippy::too_many_arguments)]
fn replace_in_value(
    value: &mut Value,
    document_id: &str,
    images: &HashMap<String, ImportedDocxImage>,
    storage: &StorageLayout,
    now: &str,
    created_files: &mut Vec<PathBuf>,
    seen: &mut HashSet<String>,
    assets: &mut Vec<DocumentAsset>,
) -> Result<(), AppError> {
    match value {
        Value::Object(map) => {
            if map.get("type").and_then(Value::as_str) == Some("image") {
                if let Some(Value::Object(attrs)) = map.get_mut("attrs") {
                    if let Some(Value::String(src)) = attrs.get_mut("src") {
                        if let Some(id) = placeholder_id(src) {
                            let image = images.get(&id).ok_or_else(|| {
                                import_error(format!("DOCX 图片 {id} 缺少关系或格式不受支持"))
                            })?;
                            let relative_path = format!(
                                "attachments/{}.{}",
                                FileStorageService::hash_bytes(&image.bytes),
                                image.extension
                            );

                            ensure_image_file(storage, &relative_path, image, created_files)?;
                            *src = relative_path.clone();

                            if seen.insert(relative_path.clone()) {
                                assets.push(DocumentAsset {
                                    id: Uuid::new_v4().to_string(),
                                    document_id: document_id.to_string(),
                                    relative_path,
                                    mime_type: Some(image.mime_type.clone()),
                                    created_at: now.to_string(),
                                });
                            }
                        }
                    }
                }
            }

            for child in map.values_mut() {
                replace_in_value(
                    child,
                    document_id,
                    images,
                    storage,
                    now,
                    created_files,
                    seen,
                    assets,
                )?;
            }
        }
        Value::Array(items) => {
            for child in items {
                replace_in_value(
                    child,
                    document_id,
                    images,
                    storage,
                    now,
                    created_files,
                    seen,
                    assets,
                )?;
            }
        }
        _ => {}
    }

    Ok(())
}

fn ensure_image_file(
    storage: &StorageLayout,
    relative_path: &str,
    image: &ImportedDocxImage,
    created_files: &mut Vec<PathBuf>,
) -> Result<(), AppError> {
    let target = storage.resolve_in_library(relative_path)?;

    if target.is_file() {
        return Ok(());
    }

    let service = FileStorageService::new(storage.clone());
    let staged = service.stage_bytes(&image.bytes, relative_path)?;

    if let Err(error) = service.commit_import(&staged) {
        service.discard_import(&staged);
        return Err(error);
    }

    created_files.push(target);
    Ok(())
}

fn placeholder_id(src: &str) -> Option<String> {
    let rest = src.strip_prefix(DOCX_IMAGE_PLACEHOLDER_PREFIX)?;
    let stem = rest.rsplit_once('.').map(|(stem, _)| stem).unwrap_or(rest);

    if stem.is_empty() {
        None
    } else {
        Some(stem.to_string())
    }
}
