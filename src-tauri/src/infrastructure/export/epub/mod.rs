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

pub(crate) struct ImageStore<'a> {
    storage: &'a StorageLayout,
    images: Vec<EpubImage>,
    by_src: HashMap<String, usize>,
    warnings: Vec<String>,
}

impl<'a> ImageStore<'a> {
    fn new(storage: &'a StorageLayout) -> Self {
        Self {
            storage,
            images: Vec::new(),
            by_src: HashMap::new(),
            warnings: Vec::new(),
        }
    }

    pub(crate) fn resolve(&mut self, src: &str) -> Option<String> {
        if let Some(index) = self.by_src.get(src) {
            return Some(self.images[*index].file_name.clone());
        }

        let image = match read_image(self.storage, src) {
            Ok(image) => image,
            Err(warning) => {
                self.warnings.push(warning);
                return None;
            }
        };

        let index = self.images.len();
        let file_name = format!("image{}.{}", index + 1, image.format.extension());
        self.images.push(EpubImage {
            file_name: file_name.clone(),
            media_type: media_type(image.format),
            bytes: image.bytes,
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

pub fn render(
    document: &EpubDocument,
    storage: &StorageLayout,
) -> Result<EpubRenderResult, AppError> {
    if document.chapters.is_empty() {
        return Err(AppError::business(
            "DOCUMENT_EXPORT_FAILED",
            "没有可导出的章节",
        ));
    }

    let mut images = ImageStore::new(storage);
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
    let bytes = package::build(document, &chapter_files, &images.images, &modified)?;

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
