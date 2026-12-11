//! 手写 OOXML 的 DOCX 渲染器。
//!
//! 不依赖第三方 DOCX 库：项目已有的 `zip` 与 `quick-xml` 足够生成标准包。
//! 输出范围只覆盖 Ripple 编辑器实际支持的节点，未知内容由上层记录 warning。

mod document_xml;
pub(crate) mod image;
mod numbering;
mod package;
mod styles;
mod xml;

use std::collections::HashMap;

use crate::domain::document_render::RenderDocument;
use crate::error::AppError;
use crate::infrastructure::filesystem::layout::StorageLayout;

use self::image::ImageFormat;
use self::numbering::OrderedListNumbering;

/// 单次导出上限，避免异常内容把内存和磁盘打满。
pub const MAX_DOCX_BYTES: u64 = 200 * 1024 * 1024;

pub struct DocxRenderResult {
    pub bytes: Vec<u8>,
    pub warnings: Vec<String>,
}

/// DOCX 渲染过程中的共享状态：图片、超链接关系与 warning。
pub(super) struct RenderContext<'a> {
    pub storage: &'a StorageLayout,
    pub media: Vec<MediaFile>,
    pub media_by_src: HashMap<String, usize>,
    pub hyperlinks: Vec<String>,
    pub hyperlink_by_url: HashMap<String, usize>,
    pub ordered_lists: Vec<OrderedListNumbering>,
    pub warnings: Vec<String>,
    pub content_width_emu: u64,
    pub content_height_emu: u64,
    pub content_width_twips: u64,
    next_doc_pr_id: u32,
    next_list_num_id: u32,
}

pub(super) struct MediaFile {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub bytes: Vec<u8>,
}

impl<'a> RenderContext<'a> {
    fn new(storage: &'a StorageLayout) -> Self {
        Self {
            storage,
            media: Vec::new(),
            media_by_src: HashMap::new(),
            hyperlinks: Vec::new(),
            hyperlink_by_url: HashMap::new(),
            ordered_lists: Vec::new(),
            warnings: Vec::new(),
            content_width_emu: 5_731_510,
            content_height_emu: 8_863_330,
            content_width_twips: 9_026,
            next_doc_pr_id: 1,
            // numId 1 保留给无序列表，有序列表从 2 开始。
            next_list_num_id: 2,
        }
    }

    pub fn warn(&mut self, message: impl Into<String>) {
        let message = message.into();

        if !self.warnings.iter().any(|item| item == &message) {
            self.warnings.push(message);
        }
    }

    /// 读取并去重图片，返回媒体索引。关系 ID 为 `rIdImage{index + 1}`。
    pub fn image(&mut self, src: &str) -> Option<usize> {
        if let Some(index) = self.media_by_src.get(src) {
            return Some(*index);
        }

        match image::read_image(self.storage, src) {
            Ok(data) => {
                if data.format == ImageFormat::Webp {
                    self.warn(format!("图片「{src}」为 WebP 格式，旧版 Word 可能无法显示"));
                }

                let index = self.media.len();
                let name = format!("image{}.{}", index + 1, data.format.extension());

                self.media.push(MediaFile {
                    name,
                    width: data.width,
                    height: data.height,
                    bytes: data.bytes,
                });
                self.media_by_src.insert(src.to_string(), index);
                Some(index)
            }
            Err(message) => {
                self.warn(message);
                None
            }
        }
    }

    /// 只允许 http / https / mailto，其他协议按纯文本导出。
    pub fn hyperlink(&mut self, url: &str) -> Option<usize> {
        let url = url.trim();
        let lowered = url.to_ascii_lowercase();

        let safe = lowered.starts_with("http://")
            || lowered.starts_with("https://")
            || lowered.starts_with("mailto:");

        if !safe {
            self.warn(format!("链接「{url}」协议不受支持，已按纯文本导出"));
            return None;
        }

        if let Some(index) = self.hyperlink_by_url.get(url) {
            return Some(*index);
        }

        let index = self.hyperlinks.len();
        self.hyperlinks.push(url.to_string());
        self.hyperlink_by_url.insert(url.to_string(), index);
        Some(index)
    }

    pub fn next_doc_pr_id(&mut self) -> u32 {
        let id = self.next_doc_pr_id;
        self.next_doc_pr_id += 1;
        id
    }

    /// 为每个有序列表分配独立 numId，避免 Word 跨列表连续编号。
    pub fn ordered_list(&mut self, start: u32) -> u32 {
        let num_id = self.next_list_num_id;
        self.next_list_num_id += 1;
        self.ordered_lists.push(OrderedListNumbering {
            num_id,
            start: start.max(1),
        });
        num_id
    }

    pub fn media(&self, index: usize) -> Option<&MediaFile> {
        self.media.get(index)
    }
}

#[derive(Debug, Clone, Copy)]
pub struct DocxOptions {
    pub cover_page: bool,
    pub include_toc: bool,
    pub page_numbers: bool,
    pub header_title: bool,
    /// 页边距，twips。
    pub margin_twips: u32,
    /// 正文字号，半磅。
    pub body_size_half_points: u32,
    /// 正文行距，240 = 单倍。
    pub line_spacing: u32,
}

impl Default for DocxOptions {
    fn default() -> Self {
        Self {
            cover_page: false,
            include_toc: false,
            page_numbers: false,
            header_title: false,
            margin_twips: 1_440,
            body_size_half_points: 21,
            line_spacing: 360,
        }
    }
}

pub fn render(
    document: &RenderDocument,
    storage: &StorageLayout,
) -> Result<DocxRenderResult, AppError> {
    render_with_options(document, storage, DocxOptions::default())
}

pub fn render_with_options(
    document: &RenderDocument,
    storage: &StorageLayout,
    options: DocxOptions,
) -> Result<DocxRenderResult, AppError> {
    let mut context = RenderContext::new(storage);
    let margin = options.margin_twips.clamp(720, 2_880) as u64;
    let content_width_twips = 11_906 - margin * 2;
    let content_height_twips = 16_838 - margin * 2;
    context.content_width_twips = content_width_twips;
    context.content_width_emu = content_width_twips * 635;
    context.content_height_emu = content_height_twips * 635;
    let body = document_xml::render_body(document, &mut context, options);
    let bytes = package::build(document, &body, &context, options)?;

    if bytes.len() as u64 > MAX_DOCX_BYTES {
        return Err(AppError::business(
            "DOCUMENT_EXPORT_TOO_LARGE",
            "导出文件超过 200 MB，请减少章节或图片后重试",
        ));
    }

    Ok(DocxRenderResult {
        bytes,
        warnings: context.warnings,
    })
}

#[cfg(test)]
mod tests;
