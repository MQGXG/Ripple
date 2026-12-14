//! DOCX 段落结构映射为导出用的块级模型。
//!
//! 书库把 DOCX 转成 EPUB 时使用这里的映射：保留标题、加粗、斜体、删除线、
//! 链接、列表、表格与图片。字体、字号、颜色、对齐、分页在 DOCX 解析阶段
//! 就没有保留，取舍与写作区 Markdown 导入一致。

use crate::domain::document_render::{Align, Block, Inline};

use super::chapters::{heading_level, normalized_style_name};
use super::{DocxImage, DocxParagraph, DocxRun, DocxTable};

pub(super) fn paragraphs_to_blocks(paragraphs: &[DocxParagraph]) -> Vec<Block> {
    let mut blocks = Vec::new();
    let mut index = 0;

    while index < paragraphs.len() {
        let paragraph = &paragraphs[index];

        if let Some(table) = paragraph.table.as_deref() {
            blocks.extend(table_blocks(table));
            index += 1;
            continue;
        }

        if let Some(image) = &paragraph.image {
            blocks.push(image_block(image));

            // 图片与文字同段时按「图片在前、文字在后」输出，与 Markdown 渲染一致。
            let inlines = paragraph_inlines(paragraph);
            if !inlines.is_empty() {
                blocks.push(Block::Paragraph {
                    inlines,
                    align: Align::Left,
                });
            }

            index += 1;
            continue;
        }

        if let Some(level) = heading_level(paragraph) {
            let inlines = paragraph_inlines(paragraph);

            if !inlines.is_empty() {
                blocks.push(Block::Heading { level, inlines });
            }

            index += 1;
            continue;
        }

        if let Some(list) = &paragraph.list {
            let (block, next) = collect_list(paragraphs, index, list.level);
            blocks.push(block);
            index = next;
            continue;
        }

        let inlines = paragraph_inlines(paragraph);

        if !inlines.is_empty() {
            blocks.push(Block::Paragraph {
                inlines,
                align: Align::Left,
            });
        }

        index += 1;
    }

    blocks
}

fn table_blocks(table: &DocxTable) -> Vec<Block> {
    let columns = table.rows.iter().map(Vec::len).max().unwrap_or(0);

    // 只有一列的多行表格在 Word 里通常是版式容器（标题 + 说明）。
    // 拍平成顺序段落，避免分页阅读时整块被推到下一列。
    if columns <= 1 {
        let mut blocks = Vec::new();

        for row in &table.rows {
            for cell in row {
                blocks.extend(paragraphs_to_blocks(cell));
            }
        }

        return blocks;
    }

    vec![Block::Table {
        rows: table
            .rows
            .iter()
            .map(|row| row.iter().map(|cell| paragraphs_to_blocks(cell)).collect())
            .collect(),
    }]
}

fn image_block(image: &DocxImage) -> Block {
    Block::Image {
        src: image.placeholder.clone(),
        width_percent: None,
        align: Align::Left,
        alt: image.alt.clone(),
    }
}

/// 收集同一层级的连续列表项；更深的层级作为当前项的子列表。
fn collect_list(paragraphs: &[DocxParagraph], start: usize, level: u8) -> (Block, usize) {
    let Some(first) = paragraphs[start].list.as_ref() else {
        return (
            Block::Paragraph {
                inlines: Vec::new(),
                align: Align::Left,
            },
            start + 1,
        );
    };

    let ordered = first.ordered;
    let start_number = first.start.max(1);
    let mut items: Vec<Vec<Block>> = Vec::new();
    let mut index = start;

    while index < paragraphs.len() {
        let Some(list) = paragraphs[index].list.as_ref() else {
            break;
        };

        // 层级回退或同级换了列表类型，交给外层重新开一个列表。
        if list.level < level || (list.level == level && list.ordered != ordered) {
            break;
        }

        if list.level > level {
            let (child, next) = collect_list(paragraphs, index, list.level);

            match items.last_mut() {
                Some(item) => item.push(child),
                None => items.push(vec![child]),
            }

            index = next;
            continue;
        }

        let mut item = Vec::new();
        let inlines = paragraph_inlines(&paragraphs[index]);

        if !inlines.is_empty() {
            item.push(Block::Paragraph {
                inlines,
                align: Align::Left,
            });
        }

        items.push(item);
        index += 1;

        // 列表项续段：沿用 Markdown 渲染的缩进 / 样式判断。
        while index < paragraphs.len()
            && is_list_continuation(&paragraphs[index])
            && !is_block_paragraph(&paragraphs[index])
        {
            let inlines = paragraph_inlines(&paragraphs[index]);

            if !inlines.is_empty() {
                if let Some(current) = items.last_mut() {
                    current.push(Block::Paragraph {
                        inlines,
                        align: Align::Left,
                    });
                }
            }

            index += 1;
        }
    }

    // 兜底：列表首段没有可输出文字时保留一个空项，避免整个列表消失。
    if items.is_empty() {
        items.push(Vec::new());
    }

    (
        Block::List {
            ordered,
            start: start_number,
            items,
        },
        index,
    )
}

fn is_block_paragraph(paragraph: &DocxParagraph) -> bool {
    paragraph.image.is_some()
        || paragraph.table.is_some()
        || heading_level(paragraph).is_some()
        || paragraph.list.is_some()
}

/// 与 `continuation_level` 保持同一口径：缩进足够或使用列表段落样式才算续段。
fn is_list_continuation(paragraph: &DocxParagraph) -> bool {
    if paragraph.list.is_some() {
        return false;
    }

    let indent = paragraph.left_indent.unwrap_or(0);
    let list_style = matches!(
        normalized_style_name(paragraph).as_deref(),
        Some("listparagraph") | Some("列表段落")
    );

    indent >= 420 || list_style
}

fn paragraph_inlines(paragraph: &DocxParagraph) -> Vec<Inline> {
    let inlines = runs_to_inlines(&paragraph.runs);

    if !inlines.is_empty() {
        return inlines;
    }

    // 没有 run 明细时退回段落汇总文本，避免老文档整段丢失。
    let mut fallback = Vec::new();

    for (index, part) in paragraph.text.split('\n').enumerate() {
        if index > 0 {
            fallback.push(Inline::line_break());
        }

        if !part.is_empty() {
            fallback.push(Inline::text(part));
        }
    }

    fallback
}

fn runs_to_inlines(runs: &[DocxRun]) -> Vec<Inline> {
    let mut inlines = Vec::new();

    for run in runs {
        push_run_inlines(&mut inlines, run);
    }

    inlines
}

fn push_run_inlines(inlines: &mut Vec<Inline>, run: &DocxRun) {
    for (index, part) in run.text.split('\n').enumerate() {
        if index > 0 {
            inlines.push(Inline::line_break());
        }

        if part.is_empty() {
            continue;
        }

        inlines.push(Inline {
            text: part.to_string(),
            bold: run.bold,
            italic: run.italic,
            underline: false,
            strike: run.strike,
            code: false,
            link: run.link.clone(),
            line_break: false,
        });
    }
}
