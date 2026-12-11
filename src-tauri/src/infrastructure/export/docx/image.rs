//! DOCX 图片读取：限制在资料库附件目录内，校验文件头并解析像素尺寸。

use crate::infrastructure::filesystem::layout::StorageLayout;

const MAX_IMAGE_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageFormat {
    Png,
    Jpeg,
    Gif,
    Webp,
}

impl ImageFormat {
    pub fn extension(self) -> &'static str {
        match self {
            ImageFormat::Png => "png",
            ImageFormat::Jpeg => "jpg",
            ImageFormat::Gif => "gif",
            ImageFormat::Webp => "webp",
        }
    }
}

#[derive(Debug)]
pub struct ImageData {
    pub format: ImageFormat,
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

/// 读取资料库内的图片。失败返回可直接展示给用户的 warning 文案。
pub fn read_image(storage: &StorageLayout, src: &str) -> Result<ImageData, String> {
    let src = src.trim();

    if !src.starts_with("attachments/") && !src.starts_with("attachments\\") {
        return Err(format!("图片「{src}」不在资料库附件目录，已跳过"));
    }

    let path = storage
        .resolve_in_library(src)
        .map_err(|_| format!("图片「{src}」路径不合法，已跳过"))?;

    if !path.is_file() {
        return Err(format!("图片「{src}」文件不存在，已跳过"));
    }

    let metadata =
        std::fs::metadata(&path).map_err(|_| format!("图片「{src}」无法读取，已跳过"))?;

    if metadata.len() > MAX_IMAGE_BYTES {
        return Err(format!("图片「{src}」超过 20 MB，已跳过"));
    }

    let bytes = std::fs::read(&path).map_err(|_| format!("图片「{src}」读取失败，已跳过"))?;
    let format =
        detect_format(&bytes).ok_or_else(|| format!("图片「{src}」格式不受支持，已跳过"))?;
    let (width, height) =
        dimensions(format, &bytes).ok_or_else(|| format!("图片「{src}」尺寸无法识别，已跳过"))?;

    if width == 0 || height == 0 {
        return Err(format!("图片「{src}」尺寸非法，已跳过"));
    }

    Ok(ImageData {
        format,
        width,
        height,
        bytes,
    })
}

pub fn detect_format(bytes: &[u8]) -> Option<ImageFormat> {
    if bytes.len() >= 8 && bytes[..8] == [0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A] {
        return Some(ImageFormat::Png);
    }

    if bytes.len() >= 3 && bytes[..3] == [0xFF, 0xD8, 0xFF] {
        return Some(ImageFormat::Jpeg);
    }

    if bytes.len() >= 6 && (&bytes[..6] == b"GIF87a" || &bytes[..6] == b"GIF89a") {
        return Some(ImageFormat::Gif);
    }

    if bytes.len() >= 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        return Some(ImageFormat::Webp);
    }

    None
}

pub fn dimensions(format: ImageFormat, bytes: &[u8]) -> Option<(u32, u32)> {
    match format {
        ImageFormat::Png => png_dimensions(bytes),
        ImageFormat::Jpeg => jpeg_dimensions(bytes),
        ImageFormat::Gif => gif_dimensions(bytes),
        ImageFormat::Webp => webp_dimensions(bytes),
    }
}

fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 24 || &bytes[12..16] != b"IHDR" {
        return None;
    }

    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);

    Some((width, height))
}

fn gif_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 10 {
        return None;
    }

    let width = u16::from_le_bytes([bytes[6], bytes[7]]) as u32;
    let height = u16::from_le_bytes([bytes[8], bytes[9]]) as u32;

    Some((width, height))
}

fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut index = 2;

    while index + 1 < bytes.len() {
        if bytes[index] != 0xFF {
            index += 1;
            continue;
        }

        let mut marker_index = index + 1;
        while marker_index < bytes.len() && bytes[marker_index] == 0xFF {
            marker_index += 1;
        }

        if marker_index >= bytes.len() {
            break;
        }

        let marker = bytes[marker_index];
        index = marker_index + 1;

        // 无长度字段的标记。
        if marker == 0xD8 || marker == 0x01 || (0xD0..=0xD7).contains(&marker) {
            continue;
        }

        if marker == 0xD9 {
            break;
        }

        if index + 2 > bytes.len() {
            break;
        }

        let length = u16::from_be_bytes([bytes[index], bytes[index + 1]]) as usize;

        if length < 2 || index + length > bytes.len() {
            break;
        }

        // SOF0..SOF15，排除 DHT / DAC / RST 等非 SOF 标记。
        if matches!(
            marker,
            0xC0..=0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF
        ) {
            if length < 7 {
                return None;
            }

            let height = u16::from_be_bytes([bytes[index + 3], bytes[index + 4]]) as u32;
            let width = u16::from_be_bytes([bytes[index + 5], bytes[index + 6]]) as u32;

            return Some((width, height));
        }

        index += length;
    }

    None
}

fn webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 30 || &bytes[..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return None;
    }

    match &bytes[12..16] {
        b"VP8X" => {
            let width = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
            let height = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
            Some((width, height))
        }
        b"VP8L" => {
            let bits = u32::from_le_bytes([bytes[21], bytes[22], bytes[23], bytes[24]]);
            let width = (bits & 0x3FFF) + 1;
            let height = ((bits >> 14) & 0x3FFF) + 1;
            Some((width, height))
        }
        b"VP8 " => {
            if bytes[23..26] != [0x9D, 0x01, 0x2A] {
                return None;
            }

            let width = (u16::from_le_bytes([bytes[26], bytes[27]]) & 0x3FFF) as u32;
            let height = (u16::from_le_bytes([bytes[28], bytes[29]]) & 0x3FFF) as u32;
            Some((width, height))
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_png_and_reads_size() {
        let mut bytes = vec![0u8; 24];
        bytes[..8].copy_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
        bytes[12..16].copy_from_slice(b"IHDR");
        bytes[16..20].copy_from_slice(&640u32.to_be_bytes());
        bytes[20..24].copy_from_slice(&480u32.to_be_bytes());

        assert_eq!(detect_format(&bytes), Some(ImageFormat::Png));
        assert_eq!(dimensions(ImageFormat::Png, &bytes), Some((640, 480)));
    }

    #[test]
    fn detects_gif_and_reads_size() {
        let mut bytes = vec![0u8; 10];
        bytes[..6].copy_from_slice(b"GIF89a");
        bytes[6..8].copy_from_slice(&320u16.to_le_bytes());
        bytes[8..10].copy_from_slice(&200u16.to_le_bytes());

        assert_eq!(detect_format(&bytes), Some(ImageFormat::Gif));
        assert_eq!(dimensions(ImageFormat::Gif, &bytes), Some((320, 200)));
    }

    #[test]
    fn rejects_unknown_format() {
        assert_eq!(detect_format(b"not an image"), None);
    }

    #[test]
    fn rejects_image_outside_attachments() {
        let root = std::env::temp_dir().join(format!("ripple-docx-image-{}", uuid::Uuid::new_v4()));
        let layout = StorageLayout::create(&root).expect("layout");

        let error = read_image(&layout, "../secret.png").expect_err("must reject");

        assert!(error.contains("附件目录"));
        let _ = std::fs::remove_dir_all(&root);
    }
}
