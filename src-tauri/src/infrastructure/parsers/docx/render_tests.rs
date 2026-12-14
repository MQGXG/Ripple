//! DOCX 段落到块级模型（`Block`）的映射测试。
//!
//! 与 `tests.rs` 分开，避免单文件超过结构检查阈值。

use super::*;
use crate::domain::document_render::Block;

#[test]
fn maps_heading_paragraph_and_inline_formatting() {
    let paragraphs = vec![
        heading("第一章", 1),
        DocxParagraph {
            text: "加粗与斜体".to_string(),
            runs: vec![
                DocxRun {
                    text: "加粗".to_string(),
                    bold: true,
                    ..Default::default()
                },
                DocxRun {
                    text: "与斜体".to_string(),
                    italic: true,
                    ..Default::default()
                },
            ],
            ..Default::default()
        },
    ];

    let blocks = render::paragraphs_to_blocks(&paragraphs);

    match &blocks[0] {
        Block::Heading { level, inlines } => {
            assert_eq!(*level, 1);
            assert_eq!(inlines.len(), 1);
            assert_eq!(inlines[0].text, "第一章");
        }
        other => panic!("expected heading, got {other:?}"),
    }

    match &blocks[1] {
        Block::Paragraph { inlines, .. } => {
            assert_eq!(inlines[0].text, "加粗");
            assert!(inlines[0].bold);
            assert_eq!(inlines[1].text, "与斜体");
            assert!(inlines[1].italic);
        }
        other => panic!("expected paragraph, got {other:?}"),
    }
}

#[test]
fn maps_nested_lists() {
    let paragraphs = vec![
        list_item("第一项", true, 0, 1),
        list_item("子项", false, 1, 1),
        list_item("第二项", true, 0, 1),
    ];

    let blocks = render::paragraphs_to_blocks(&paragraphs);

    assert_eq!(blocks.len(), 1);

    match &blocks[0] {
        Block::List {
            ordered,
            start,
            items,
        } => {
            assert!(*ordered);
            assert_eq!(*start, 1);
            assert_eq!(items.len(), 2);
            assert!(matches!(
                items[0].last(),
                Some(Block::List { ordered: false, .. })
            ));
        }
        other => panic!("expected list, got {other:?}"),
    }
}

#[test]
fn flattens_single_column_tables() {
    let table = DocxTable {
        rows: vec![
            vec![vec![text_paragraph("说明标题")]],
            vec![vec![text_paragraph("说明正文")]],
        ],
    };
    let paragraphs = vec![DocxParagraph {
        table: Some(Box::new(table)),
        ..Default::default()
    }];

    let blocks = render::paragraphs_to_blocks(&paragraphs);

    assert_eq!(blocks.len(), 2);
    assert!(matches!(blocks[0], Block::Paragraph { .. }));
    assert!(matches!(blocks[1], Block::Paragraph { .. }));
}

#[test]
fn maps_tables_and_images() {
    let table = DocxTable {
        rows: vec![vec![vec![text_paragraph("A")], vec![text_paragraph("B")]]],
    };
    let paragraphs = vec![
        DocxParagraph {
            table: Some(Box::new(table)),
            ..Default::default()
        },
        DocxParagraph {
            image: Some(DocxImage {
                placeholder: "attachments/__docx_import__/rId5.png".to_string(),
                alt: "封面".to_string(),
            }),
            ..Default::default()
        },
    ];

    let blocks = render::paragraphs_to_blocks(&paragraphs);

    assert!(matches!(blocks[0], Block::Table { .. }));

    match &blocks[1] {
        Block::Image { src, alt, .. } => {
            assert_eq!(src, "attachments/__docx_import__/rId5.png");
            assert_eq!(alt, "封面");
        }
        other => panic!("expected image, got {other:?}"),
    }
}

fn heading(text: &str, level: u8) -> DocxParagraph {
    DocxParagraph {
        text: text.to_string(),
        runs: vec![DocxRun {
            text: text.to_string(),
            ..Default::default()
        }],
        outline_level: Some(level.saturating_sub(1)),
        ..Default::default()
    }
}

fn text_paragraph(text: &str) -> DocxParagraph {
    DocxParagraph {
        text: text.to_string(),
        runs: vec![DocxRun {
            text: text.to_string(),
            ..Default::default()
        }],
        ..Default::default()
    }
}

fn list_item(text: &str, ordered: bool, level: u8, start: u32) -> DocxParagraph {
    DocxParagraph {
        text: text.to_string(),
        runs: vec![DocxRun {
            text: text.to_string(),
            ..Default::default()
        }],
        list: Some(DocxList {
            ordered,
            level,
            start,
        }),
        list_level: level,
        ..Default::default()
    }
}
