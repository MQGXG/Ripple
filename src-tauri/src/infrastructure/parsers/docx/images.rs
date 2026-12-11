//! 提交导入时从 DOCX 中读取图片二进制，供 application 层写入资料库附件。

use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::error::AppError;

use super::links::parse_relationships;
use super::{ensure_limits, zip_error};

const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

pub struct ImportedDocxImage {
    pub bytes: Vec<u8>,
    pub extension: String,
    pub mime_type: String,
}

/// 读取 `word/media` 中的图片，key 为关系 ID（如 `rId5`）。
/// 不支持的格式和缺失条目直接跳过，预览阶段已经给出 warning。
pub fn extract_docx_images(path: &Path) -> Result<HashMap<String, ImportedDocxImage>, AppError> {
    let file = File::open(path)?;
    let mut archive = zip::ZipArchive::new(file).map_err(zip_error)?;
    ensure_limits(&mut archive)?;

    let relationships = super::read_entry(&mut archive, "word/_rels/document.xml.rels")
        .ok()
        .map(|xml| parse_relationships(&xml))
        .unwrap_or_default();
    let mut images = HashMap::new();

    for (id, target) in relationships {
        if !target.starts_with("media/") {
            continue;
        }

        let Some(bytes) = read_image_entry(&mut archive, &format!("word/{target}"))? else {
            continue;
        };
        let Some((extension, mime_type)) = detect_image(&bytes) else {
            continue;
        };

        images.insert(
            id,
            ImportedDocxImage {
                bytes,
                extension: extension.to_string(),
                mime_type: mime_type.to_string(),
            },
        );
    }

    Ok(images)
}

fn read_image_entry(
    archive: &mut zip::ZipArchive<File>,
    name: &str,
) -> Result<Option<Vec<u8>>, AppError> {
    let Ok(mut entry) = archive.by_name(name) else {
        return Ok(None);
    };

    if entry.size() > MAX_IMAGE_BYTES {
        return Ok(None);
    }

    let mut bytes = Vec::new();
    entry
        .by_ref()
        .take(MAX_IMAGE_BYTES + 1)
        .read_to_end(&mut bytes)?;

    if bytes.len() as u64 > MAX_IMAGE_BYTES {
        return Ok(None);
    }

    Ok(Some(bytes))
}

fn detect_image(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some(("png", "image/png"));
    }

    if bytes.len() >= 3 && bytes[..3] == [0xFF, 0xD8, 0xFF] {
        return Some(("jpg", "image/jpeg"));
    }

    if bytes.len() >= 6 && (&bytes[..6] == b"GIF87a" || &bytes[..6] == b"GIF89a") {
        return Some(("gif", "image/gif"));
    }

    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(("webp", "image/webp"));
    }

    None
}
