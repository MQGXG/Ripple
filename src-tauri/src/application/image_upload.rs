use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

pub const MAX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;

#[derive(Debug)]
pub struct ValidatedImage {
    pub path: PathBuf,
    pub extension: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageSourceError {
    InvalidPath,
    Missing,
    Unreadable,
    Empty,
    TooLarge,
    Unsupported,
}

impl ImageSourceError {
    pub fn message(self) -> &'static str {
        match self {
            Self::InvalidPath => "图片路径为空或过长",
            Self::Missing => "图片文件不存在",
            Self::Unreadable => "无法读取图片",
            Self::Empty => "图片文件为空",
            Self::TooLarge => "图片不能超过 10 MB",
            Self::Unsupported => "只支持 PNG、JPG、WebP 图片",
        }
    }
}

/// 校验用户选择的本地图片，只接受真实文件头匹配的 PNG / JPG / WebP。
pub fn validate_image_source(path: &str) -> Result<ValidatedImage, ImageSourceError> {
    let trimmed = path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > 4_096 {
        return Err(ImageSourceError::InvalidPath);
    }

    let target = Path::new(trimmed);

    if !target.is_file() {
        return Err(ImageSourceError::Missing);
    }

    let metadata = std::fs::metadata(target).map_err(|_| ImageSourceError::Unreadable)?;

    if metadata.len() == 0 {
        return Err(ImageSourceError::Empty);
    }

    if metadata.len() > MAX_IMAGE_BYTES {
        return Err(ImageSourceError::TooLarge);
    }

    let mut header = [0u8; 12];
    let mut file = File::open(target).map_err(|_| ImageSourceError::Unreadable)?;
    let read = file
        .read(&mut header)
        .map_err(|_| ImageSourceError::Unreadable)?;

    let extension = detect_image_format(&header[..read]).ok_or(ImageSourceError::Unsupported)?;

    Ok(ValidatedImage {
        path: target.to_path_buf(),
        extension,
    })
}

fn detect_image_format(header: &[u8]) -> Option<&'static str> {
    if header.starts_with(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Some("png");
    }

    if header.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("jpg");
    }

    if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
        return Some("webp");
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ripple-image-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("dir");
        dir
    }

    #[test]
    fn accepts_png_header_and_rejects_other_files() {
        let dir = temp_dir();
        let png = dir.join("cover.png");
        std::fs::write(
            &png,
            [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0],
        )
        .expect("write");
        let image = validate_image_source(&png.to_string_lossy()).expect("png");
        assert_eq!(image.extension, "png");

        let text = dir.join("notes.png");
        std::fs::write(&text, b"hello").expect("write");
        assert_eq!(
            validate_image_source(&text.to_string_lossy()).unwrap_err(),
            ImageSourceError::Unsupported
        );

        let _ = std::fs::remove_dir_all(&dir);
    }
}
