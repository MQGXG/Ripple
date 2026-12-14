//! 手写 EPUB 3 渲染器。
//!
//! 复用 `domain::document_render` 的中间模型，把作品章节渲染为 XHTML，
//! 再按 EPUB 规范打包。图片只允许来自资料库 `attachments/`，失败降级为 warning。

mod package;
mod xhtml;

#[cfg(test)]
#[path = "tests.rs"]
mod tests;

use std::collections::HashMap;

use crate::domain::document_render::Block;
use crate::error::AppError;
use crate::infrastructure::export::docx::image::{read_image, ImageFormat};
use crate::infrastructure::filesystem::layout::StorageLayout;

/// 单次导出上限，避免异常内容把内存和磁盘打满。
pub const MAX_EPUB_BYTES: u64 = 200 * 1024 * 1024;

pub struct EpubChapter {
    pub title: String,
    pub volume_title: Option<String>,
    pub blocks: Vec<Block>,
}

pub struct EpubDocument {
    pub title: String,
    pub author: Option<String>,
    pub language: String,
    pub chapters: Vec<EpubChapter>,
}

pub struct EpubRenderResult {
    pub bytes: Vec<u8>,
    pub warnings: Vec<String>,
    pub chapters: usize,
}

pub(crate) struct EpubImage {
    pub file_name: String,
    pub media_type: &'static str,
    pub bytes: Vec<u8>,
}

/// 直接传入的图片数据，供书库把 DOCX 转 EPUB 时使用。
///
/// 这类图片还没落到资料库，不能走 `read_image` 的附件路径校验。
pub struct MemoryImage {
    pub bytes: Vec<u8>,
    pub format: ImageFormat,
}

pub(crate) struct ImageStore<'a> {
    storage: &'a StorageLayout,
    memory: &'a HashMap<String, MemoryImage>,
    images: Vec<EpubImage>,
    by_src: HashMap<String, usize>,
    warnings: Vec<String>,
}

impl<'a> ImageStore<'a> {
    fn new(storage: &'a StorageLayout, memory: &'a HashMap<String, MemoryImage>) -> Self {
        Self {
            storage,
            memory,
            images: Vec::new(),
            by_src: HashMap::new(),
            warnings: Vec::new(),
        }
    }

    pub(crate) fn resolve(&mut self, src: &str) -> Option<String> {
        if let Some(index) = self.by_src.get(src) {
            return Some(self.images[*index].file_name.clone());
        }

        // 优先取内存图片，其次才读资料库附件。
        let (format, bytes) = if let Some(image) = self.memory.get(src) {
            (image.format, image.bytes.clone())
        } else {
            let image = match read_image(self.storage, src) {
                Ok(image) => image,
                Err(warning) => {
                    self.warnings.push(warning);
                    return None;
                }
            };

            (image.format, image.bytes)
        };

        let index = self.images.len();
        let file_name = format!("image{}.{}", index + 1, format.extension());
        self.images.push(EpubImage {
            file_name: file_name.clone(),
            media_type: media_type(format),
            bytes,
        });
        self.by_src.insert(src.to_string(), index);

        Some(file_name)
    }
}

fn media_type(format: ImageFormat) -> &'static str {
    match format {
        ImageFormat::Png => "image/png",
        ImageFormat::Jpeg => "image/jpeg",
        ImageFormat::Gif => "image/gif",
        ImageFormat::Webp => "image/webp",
    }
}

/// 导出作品 EPUB。图片来自资料库 `attachments/`。
pub fn render(
    document: &EpubDocument,
    storage: &StorageLayout,
) -> Result<EpubRenderResult, AppError> {
    render_with_style(document, storage, &HashMap::new(), package::STYLE_CSS)
}

/// 书库导入 DOCX 时使用：图片在内存中，样式更接近普通 EPUB 阅读排版。
pub(crate) fn render_for_reader(
    document: &EpubDocument,
    storage: &StorageLayout,
    memory: &HashMap<String, MemoryImage>,
) -> Result<EpubRenderResult, AppError> {
    render_with_style(document, storage, memory, package::READER_STYLE_CSS)
}

fn render_with_style(
    document: &EpubDocument,
    storage: &StorageLayout,
    memory: &HashMap<String, MemoryImage>,
    css: &str,
) -> Result<EpubRenderResult, AppError> {
    if document.chapters.is_empty() {
        return Err(AppError::business(
            "DOCUMENT_EXPORT_FAILED",
            "没有可导出的章节",
        ));
    }

    let mut images = ImageStore::new(storage, memory);
    let mut chapter_files = Vec::with_capacity(document.chapters.len());

    for chapter in &document.chapters {
        chapter_files.push(xhtml::render_chapter(
            &document.title,
            &chapter.title,
            &chapter.blocks,
            &mut images,
        ));
    }

    let modified = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string();
    let bytes = package::build(document, &chapter_files, &images.images, &modified, css)?;

    if bytes.len() as u64 > MAX_EPUB_BYTES {
        return Err(AppError::business(
            "DOCUMENT_EXPORT_TOO_LARGE",
            "导出文件超过 200 MB，请减少章节或图片后再试",
        ));
    }

    Ok(EpubRenderResult {
        bytes,
        warnings: images.warnings,
        chapters: document.chapters.len(),
    })
}
