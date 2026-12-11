//! 手写 OOXML 的 DOCX 渲染器。
//!
//! 不依赖第三方 DOCX 库：项目已有的 `zip` 与 `quick-xml` 足够生成标准包。
//! 输出范围只覆盖 Ripple 编辑器实际支持的节点，未知内容由上层记录 warning。

mod document_xml;
mod image;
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

#[derive(Debug, Clone, Copy, Default)]
pub struct DocxOptions {
    pub cover_page: bool,
    pub include_toc: bool,
    pub page_numbers: bool,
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
mod tests {
    use std::io::{Cursor, Read};

    use super::*;
    use crate::domain::document_render::{Align, Block, Inline};

    fn temp_layout() -> StorageLayout {
        let root =
            std::env::temp_dir().join(format!("ripple-docx-export-{}", uuid::Uuid::new_v4()));

        StorageLayout::create(&root).expect("layout should be created")
    }

    fn read_part(bytes: Vec<u8>, name: &str) -> String {
        let mut archive = zip::ZipArchive::new(Cursor::new(bytes)).expect("zip");
        let mut text = String::new();

        archive
            .by_name(name)
            .expect("part")
            .read_to_string(&mut text)
            .expect("read part");

        text
    }

    #[test]
    fn builds_valid_docx_package() {
        let layout = temp_layout();
        let document = RenderDocument {
            title: Some("测试作品".to_string()),
            author: Some("作者".to_string()),
            subtitle: Some("简介".to_string()),
            blocks: vec![
                Block::Heading {
                    level: 2,
                    inlines: vec![Inline::text("第一章")],
                },
                Block::Paragraph {
                    inlines: vec![Inline::text("正文 & <测试>")],
                    align: Align::Center,
                },
                Block::List {
                    ordered: true,
                    start: 1,
                    items: vec![vec![Block::Paragraph {
                        inlines: vec![Inline::text("列表项")],
                        align: Align::Left,
                    }]],
                },
                Block::Table {
                    rows: vec![vec![vec![Block::Paragraph {
                        inlines: vec![Inline::text("单元格")],
                        align: Align::Left,
                    }]]],
                },
                Block::Code {
                    text: "let x = 1;\n".to_string(),
                },
                Block::Rule,
            ],
        };

        let result = render(&document, &layout).expect("render should succeed");

        assert!(result.warnings.is_empty());

        let mut archive = zip::ZipArchive::new(Cursor::new(result.bytes)).expect("zip");

        for name in [
            "[Content_Types].xml",
            "_rels/.rels",
            "docProps/core.xml",
            "docProps/app.xml",
            "word/document.xml",
            "word/styles.xml",
            "word/numbering.xml",
            "word/_rels/document.xml.rels",
        ] {
            assert!(archive.by_name(name).is_ok(), "missing {name}");
        }

        let mut document_xml = String::new();
        archive
            .by_name("word/document.xml")
            .expect("document.xml")
            .read_to_string(&mut document_xml)
            .expect("read document.xml");

        assert!(document_xml.contains("测试作品"));
        assert!(document_xml.contains("正文 &amp; &lt;测试&gt;"));
        assert!(document_xml.contains(r#"<w:jc w:val="center"/>"#));
        assert!(document_xml.contains(r#"<w:numId w:val="2"/>"#));
        assert!(document_xml.contains("<w:tbl>"));
        assert!(document_xml.contains(r#"<w:pStyle w:val="Heading2"/>"#));

        let mut rels = String::new();
        archive
            .by_name("word/_rels/document.xml.rels")
            .expect("rels")
            .read_to_string(&mut rels)
            .expect("read rels");

        assert!(rels.contains("relationships/styles"));
        assert!(rels.contains("relationships/numbering"));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn embeds_images_from_library() {
        let layout = temp_layout();
        let mut png = vec![0u8; 24];
        png[..8].copy_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
        png[12..16].copy_from_slice(b"IHDR");
        png[16..20].copy_from_slice(&2u32.to_be_bytes());
        png[20..24].copy_from_slice(&1u32.to_be_bytes());
        std::fs::write(layout.attachments_dir.join("pic.png"), &png).expect("write png");

        let document = RenderDocument {
            blocks: vec![Block::Image {
                src: "attachments/pic.png".to_string(),
                width_percent: Some(50),
                align: Align::Center,
                alt: "示意图".to_string(),
            }],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");

        assert!(result.warnings.is_empty());

        let mut archive = zip::ZipArchive::new(Cursor::new(result.bytes)).expect("zip");

        assert!(archive.by_name("word/media/image1.png").is_ok());

        let mut rels = String::new();
        archive
            .by_name("word/_rels/document.xml.rels")
            .expect("rels")
            .read_to_string(&mut rels)
            .expect("read rels");

        assert!(rels.contains("rIdImage1"));
        assert!(rels.contains("media/image1.png"));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn warns_and_skips_missing_image() {
        let layout = temp_layout();
        let document = RenderDocument {
            blocks: vec![Block::Image {
                src: "attachments/missing.png".to_string(),
                width_percent: None,
                align: Align::Center,
                alt: String::new(),
            }],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");

        assert_eq!(result.warnings.len(), 1);
        assert!(result.warnings[0].contains("不存在"));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn numbers_each_ordered_list_independently() {
        let layout = temp_layout();
        let document = RenderDocument {
            blocks: vec![
                Block::List {
                    ordered: true,
                    start: 1,
                    items: vec![vec![Block::Paragraph {
                        inlines: vec![Inline::text("甲")],
                        align: Align::Left,
                    }]],
                },
                Block::Paragraph {
                    inlines: vec![Inline::text("分隔")],
                    align: Align::Left,
                },
                Block::List {
                    ordered: true,
                    start: 5,
                    items: vec![vec![Block::Paragraph {
                        inlines: vec![Inline::text("乙")],
                        align: Align::Left,
                    }]],
                },
            ],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");
        let body = read_part(result.bytes.clone(), "word/document.xml");

        assert!(body.contains(r#"<w:numId w:val="2"/>"#));
        assert!(body.contains(r#"<w:numId w:val="3"/>"#));

        let numbering = read_part(result.bytes, "word/numbering.xml");
        assert!(numbering.contains(r#"<w:startOverride w:val="5"/>"#));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn indents_list_item_continuation_paragraphs() {
        let layout = temp_layout();
        let document = RenderDocument {
            blocks: vec![Block::List {
                ordered: false,
                start: 1,
                items: vec![vec![
                    Block::Paragraph {
                        inlines: vec![Inline::text("第一段")],
                        align: Align::Left,
                    },
                    Block::Paragraph {
                        inlines: vec![Inline::text("第二段")],
                        align: Align::Left,
                    },
                ]],
            }],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");
        let body = read_part(result.bytes, "word/document.xml");

        assert_eq!(body.matches(r#"<w:ind w:left="420"/>"#).count(), 1);

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn clamps_tall_images_to_page_height() {
        let layout = temp_layout();
        let mut png = vec![0u8; 24];
        png[..8].copy_from_slice(&[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A]);
        png[12..16].copy_from_slice(b"IHDR");
        png[16..20].copy_from_slice(&10u32.to_be_bytes());
        png[20..24].copy_from_slice(&10000u32.to_be_bytes());
        std::fs::write(layout.attachments_dir.join("tall.png"), &png).expect("write png");

        let document = RenderDocument {
            blocks: vec![Block::Image {
                src: "attachments/tall.png".to_string(),
                width_percent: Some(100),
                align: Align::Center,
                alt: String::new(),
            }],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");
        let body = read_part(result.bytes, "word/document.xml");

        assert!(body.contains(r#"cy="8863330""#));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn converts_text_newlines_and_tabs_to_word_breaks() {
        let layout = temp_layout();
        let document = RenderDocument {
            blocks: vec![Block::Paragraph {
                inlines: vec![Inline::text("第一行\n第二行\t制表")],
                align: Align::Left,
            }],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");
        let body = read_part(result.bytes, "word/document.xml");

        assert!(body.contains("<w:br/>"));
        assert!(body.contains("<w:tab/>"));
        assert!(body.contains("第一行"));
        assert!(body.contains("第二行"));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn formats_table_header_and_prevents_row_splitting() {
        let layout = temp_layout();
        let document = RenderDocument {
            blocks: vec![Block::Table {
                rows: vec![
                    vec![
                        vec![Block::Paragraph {
                            inlines: vec![Inline::text("表头 A")],
                            align: Align::Left,
                        }],
                        vec![Block::Paragraph {
                            inlines: vec![Inline::text("表头 B")],
                            align: Align::Left,
                        }],
                    ],
                    vec![
                        vec![Block::Paragraph {
                            inlines: vec![Inline::text("单元格")],
                            align: Align::Left,
                        }],
                        vec![Block::Paragraph {
                            inlines: vec![Inline::text("值")],
                            align: Align::Left,
                        }],
                    ],
                ],
            }],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");
        let body = read_part(result.bytes, "word/document.xml");
        let table = &body[body.find("<w:tbl>").expect("table")..];

        assert!(table.contains("<w:cantSplit/>"));
        assert!(table.contains(r#"w:fill="F2F2F2""#));
        assert!(table.contains("<w:b/>"));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn adds_cover_toc_and_page_numbers() {
        let layout = temp_layout();
        let document = RenderDocument {
            title: Some("作品".to_string()),
            author: Some("作者".to_string()),
            blocks: vec![Block::Heading {
                level: 1,
                inlines: vec![Inline::text("第一章")],
            }],
            ..RenderDocument::default()
        };

        let result = render_with_options(
            &document,
            &layout,
            DocxOptions {
                cover_page: true,
                include_toc: true,
                page_numbers: true,
            },
        )
        .expect("render should succeed");
        let bytes = result.bytes;

        let document_xml = read_part(bytes.clone(), "word/document.xml");
        assert!(document_xml.contains("TOC \\o"));
        assert!(document_xml.contains("w:footerReference"));
        assert!(document_xml.matches(r#"<w:br w:type="page"/>"#).count() >= 2);

        let footer = read_part(bytes.clone(), "word/footer1.xml");
        assert!(footer.contains("PAGE"));

        let settings = read_part(bytes.clone(), "word/settings.xml");
        assert!(settings.contains("updateFields"));

        let content_types = read_part(bytes, "[Content_Types].xml");
        assert!(content_types.contains("/word/footer1.xml"));
        assert!(content_types.contains("/word/settings.xml"));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn renders_well_formed_xml_parts() {
        let layout = temp_layout();
        let document = RenderDocument {
            title: Some("标题 & <介绍>".to_string()),
            blocks: vec![
                Block::Paragraph {
                    inlines: vec![Inline::text("正文 \"引号\" '单引号'")],
                    align: Align::Left,
                },
                Block::Paragraph {
                    inlines: vec![Inline {
                        text: "链接".to_string(),
                        link: Some("https://example.com/?a=1&b=2".to_string()),
                        ..Inline::default()
                    }],
                    align: Align::Left,
                },
            ],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");
        let mut archive = zip::ZipArchive::new(Cursor::new(result.bytes)).expect("zip");

        for index in 0..archive.len() {
            let name = archive.by_index(index).expect("entry").name().to_string();

            if !name.ends_with(".xml") && !name.ends_with(".rels") {
                continue;
            }

            let mut content = String::new();
            archive
                .by_name(&name)
                .expect("part")
                .read_to_string(&mut content)
                .expect("read part");

            let mut reader = quick_xml::Reader::from_str(&content);

            loop {
                match reader.read_event() {
                    Ok(quick_xml::events::Event::Eof) => break,
                    Ok(_) => {}
                    Err(error) => panic!("{name} 不是良构 XML：{error}"),
                }
            }
        }

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn degrades_unsafe_links_to_text() {
        let layout = temp_layout();
        let document = RenderDocument {
            blocks: vec![Block::Paragraph {
                inlines: vec![Inline {
                    text: "危险链接".to_string(),
                    link: Some("javascript:alert(1)".to_string()),
                    ..Inline::default()
                }],
                align: Align::Left,
            }],
            ..RenderDocument::default()
        };

        let result = render(&document, &layout).expect("render should succeed");

        assert!(result
            .warnings
            .iter()
            .any(|warning| warning.contains("协议不受支持")));

        let mut archive = zip::ZipArchive::new(Cursor::new(result.bytes)).expect("zip");
        let mut document_xml = String::new();
        archive
            .by_name("word/document.xml")
            .expect("document.xml")
            .read_to_string(&mut document_xml)
            .expect("read document.xml");

        assert!(!document_xml.contains("w:hyperlink"));
        assert!(document_xml.contains("危险链接"));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    #[ignore = "manual smoke: writes a real .docx for Word/WPS validation"]
    fn write_smoke_sample() {
        let layout = temp_layout();
        const PNG: &[u8] = &[
            137, 80, 78, 71, 13, 10, 26, 10, 0, 0, 0, 13, 73, 72, 68, 82, 0, 0, 0, 1, 0, 0, 0, 1,
            8, 6, 0, 0, 0, 31, 21, 196, 137, 0, 0, 0, 13, 73, 68, 65, 84, 120, 218, 99, 252, 207,
            192, 80, 15, 0, 4, 133, 1, 128, 132, 169, 140, 33, 0, 0, 0, 0, 73, 69, 78, 68, 174, 66,
            96, 130,
        ];
        std::fs::write(layout.attachments_dir.join("smoke.png"), PNG).expect("write png");

        let document = RenderDocument {
            title: Some("观澜导出样例".to_string()),
            author: Some("测试作者".to_string()),
            subtitle: Some("用于 Word / WPS 冒烟验证".to_string()),
            blocks: vec![
                Block::Heading {
                    level: 2,
                    inlines: vec![Inline::text("第一章 中文标题")],
                },
                Block::Paragraph {
                    inlines: vec![
                        Inline::text("普通正文，包含"),
                        Inline {
                            bold: true,
                            ..Inline::text("加粗")
                        },
                        Inline::text("、"),
                        Inline {
                            italic: true,
                            ..Inline::text("斜体")
                        },
                        Inline::text("与"),
                        Inline {
                            strike: true,
                            ..Inline::text("删除线")
                        },
                        Inline::text("。"),
                    ],
                    align: Align::Left,
                },
                Block::List {
                    ordered: true,
                    start: 1,
                    items: vec![
                        vec![Block::Paragraph {
                            inlines: vec![Inline::text("有序列表第一项")],
                            align: Align::Left,
                        }],
                        vec![
                            Block::Paragraph {
                                inlines: vec![Inline::text("有序列表第二项")],
                                align: Align::Left,
                            },
                            Block::Paragraph {
                                inlines: vec![Inline::text("列表项续段，应与列表文字对齐")],
                                align: Align::Left,
                            },
                        ],
                    ],
                },
                Block::Paragraph {
                    inlines: vec![Inline::text("列表之间的正文")],
                    align: Align::Left,
                },
                Block::List {
                    ordered: true,
                    start: 1,
                    items: vec![vec![Block::Paragraph {
                        inlines: vec![Inline::text("第二个有序列表第一项")],
                        align: Align::Left,
                    }]],
                },
                Block::List {
                    ordered: true,
                    start: 5,
                    items: vec![vec![Block::Paragraph {
                        inlines: vec![Inline::text("从 5 开始的有序列表")],
                        align: Align::Left,
                    }]],
                },
                Block::Table {
                    rows: vec![
                        vec![
                            vec![Block::Paragraph {
                                inlines: vec![Inline::text("表头 A")],
                                align: Align::Left,
                            }],
                            vec![Block::Paragraph {
                                inlines: vec![Inline::text("表头 B")],
                                align: Align::Left,
                            }],
                        ],
                        vec![
                            vec![Block::Paragraph {
                                inlines: vec![Inline::text("单元格 1")],
                                align: Align::Left,
                            }],
                            vec![Block::Paragraph {
                                inlines: vec![Inline::text("单元格 2")],
                                align: Align::Left,
                            }],
                        ],
                    ],
                },
                Block::Paragraph {
                    inlines: vec![Inline {
                        text: "观澜链接".to_string(),
                        link: Some("https://example.com".to_string()),
                        ..Inline::default()
                    }],
                    align: Align::Left,
                },
                Block::Image {
                    src: "attachments/smoke.png".to_string(),
                    width_percent: Some(25),
                    align: Align::Center,
                    alt: "冒烟图片".to_string(),
                },
            ],
        };

        let result = render_with_options(
            &document,
            &layout,
            DocxOptions {
                cover_page: true,
                include_toc: true,
                page_numbers: true,
            },
        )
        .expect("render should succeed");
        let path = std::env::temp_dir().join("ripple-docx-smoke.docx");

        std::fs::write(&path, &result.bytes).expect("write sample");

        println!("docx sample: {}", path.display());
        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
