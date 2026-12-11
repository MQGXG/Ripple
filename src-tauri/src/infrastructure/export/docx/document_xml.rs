//! 将中间模型渲染为 `word/document.xml` 的 body 片段。

use crate::domain::document_render::{Align, Block, Inline, RenderDocument};

use super::numbering::BULLET_NUM_ID;
use super::xml;
use super::{DocxOptions, RenderContext};

/// A4 去掉左右各 2.54 cm 页边距后的正文宽度（EMU）。
const CONTENT_WIDTH_EMU: u64 = 5_731_510;
/// A4 去掉上下各 2.54 cm 页边距后的正文可用高度（EMU）。
/// 与 `package.rs` 中 `SECT_PR` 的 `w:pgSz` / `w:pgMar` 保持一致。
const CONTENT_HEIGHT_EMU: u64 = 13_958 * 635;
/// A4 正文宽度（twips），用于表格列宽。
const CONTENT_WIDTH_TWIPS: u64 = 9_026;
const PAGE_BREAK: &str = r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#;
const TOC_FIELD: &str = r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> TOC \o "1-3" \h \z \u </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>请在 Word 中更新目录</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;

#[derive(Clone, Copy, Default)]
struct Flags {
    quote: bool,
    list: Option<ListMarker>,
    /// 列表项后续段落：只保留与列表文字对齐的缩进，不再输出标记。
    list_cont: Option<u8>,
    /// 表格首行：文字加粗，单元格加底纹。
    header: bool,
}

#[derive(Clone, Copy)]
struct ListMarker {
    num_id: u32,
    level: u8,
}

pub fn render_body(
    document: &RenderDocument,
    context: &mut RenderContext,
    options: DocxOptions,
) -> String {
    let mut output = String::new();

    if let Some(title) = trimmed(document.title.as_deref()) {
        render_paragraph(
            &[Inline::text(title)],
            Align::Center,
            Some("Title"),
            context,
            &mut output,
            Flags::default(),
        );
    }

    if let Some(author) = trimmed(document.author.as_deref()) {
        render_paragraph(
            &[Inline::text(format!("作者：{author}"))],
            Align::Center,
            None,
            context,
            &mut output,
            Flags::default(),
        );
    }

    if let Some(subtitle) = trimmed(document.subtitle.as_deref()) {
        render_paragraph(
            &[Inline::text(subtitle)],
            Align::Left,
            None,
            context,
            &mut output,
            Flags::default(),
        );
    }

    if options.cover_page {
        output.push_str(PAGE_BREAK);
    }

    if options.include_toc {
        output.push_str(TOC_FIELD);
        output.push_str(PAGE_BREAK);
    }

    render_blocks(&document.blocks, context, &mut output, Flags::default());

    output
}

fn render_blocks(blocks: &[Block], context: &mut RenderContext, output: &mut String, flags: Flags) {
    for block in blocks {
        match block {
            Block::Heading { level, inlines } => {
                let style = format!("Heading{}", (*level).clamp(1, 6));

                render_paragraph(inlines, Align::Left, Some(&style), context, output, flags);
            }
            Block::Paragraph { inlines, align } => {
                let style = if flags.quote { Some("Quote") } else { None };

                render_paragraph(inlines, *align, style, context, output, flags);
            }
            Block::Quote { blocks } => {
                render_blocks(
                    blocks,
                    context,
                    output,
                    Flags {
                        quote: true,
                        ..flags
                    },
                );
            }
            Block::List {
                ordered,
                start,
                items,
            } => {
                render_list(items, *ordered, *start, 0, context, output, flags);
            }
            Block::Code { text } => render_code(text, context, output),
            Block::Rule => render_rule(output),
            Block::Image {
                src,
                width_percent,
                align,
                alt,
            } => render_image(src, *width_percent, *align, alt, context, output),
            Block::Table { rows } => render_table(rows, context, output),
            Block::PageBreak => {
                output.push_str(r#"<w:p><w:r><w:br w:type="page"/></w:r></w:p>"#);
            }
        }
    }
}

fn render_list(
    items: &[Vec<Block>],
    ordered: bool,
    start: u32,
    level: u8,
    context: &mut RenderContext,
    output: &mut String,
    flags: Flags,
) {
    let level = level.min(8);
    let num_id = if ordered {
        context.ordered_list(start)
    } else {
        BULLET_NUM_ID
    };

    for item in items {
        let mut marker_pending = true;

        for block in item {
            match block {
                Block::List {
                    ordered: nested_ordered,
                    start: nested_start,
                    items: nested_items,
                } => {
                    render_list(
                        nested_items,
                        *nested_ordered,
                        *nested_start,
                        level + 1,
                        context,
                        output,
                        flags,
                    );
                }
                Block::Paragraph { inlines, align } => {
                    let marker = if marker_pending {
                        Some(ListMarker { num_id, level })
                    } else {
                        None
                    };

                    render_paragraph(
                        inlines,
                        *align,
                        if flags.quote { Some("Quote") } else { None },
                        context,
                        output,
                        Flags {
                            quote: flags.quote,
                            header: flags.header,
                            list: marker,
                            list_cont: if marker_pending { None } else { Some(level) },
                        },
                    );
                    marker_pending = false;
                }
                other => {
                    if marker_pending {
                        render_paragraph(
                            &[],
                            Align::Left,
                            if flags.quote { Some("Quote") } else { None },
                            context,
                            output,
                            Flags {
                                quote: flags.quote,
                                header: flags.header,
                                list: Some(ListMarker { num_id, level }),
                                list_cont: None,
                            },
                        );
                        marker_pending = false;
                    }

                    render_blocks(
                        std::slice::from_ref(other),
                        context,
                        output,
                        Flags {
                            quote: flags.quote,
                            header: flags.header,
                            list: None,
                            list_cont: Some(level),
                        },
                    );
                }
            }
        }

        // 空列表项也要保留一个项目符号，避免编号丢失。
        if marker_pending {
            render_paragraph(
                &[],
                Align::Left,
                if flags.quote { Some("Quote") } else { None },
                context,
                output,
                Flags {
                    quote: flags.quote,
                    header: flags.header,
                    list: Some(ListMarker { num_id, level }),
                    list_cont: None,
                },
            );
        }
    }
}

fn render_paragraph(
    inlines: &[Inline],
    align: Align,
    style: Option<&str>,
    context: &mut RenderContext,
    output: &mut String,
    flags: Flags,
) {
    output.push_str("<w:p>");
    push_paragraph_properties(output, align, style, flags);
    render_inlines(inlines, context, output, flags.header);
    output.push_str("</w:p>");
}

fn push_paragraph_properties(output: &mut String, align: Align, style: Option<&str>, flags: Flags) {
    if style.is_none() && flags.list.is_none() && flags.list_cont.is_none() && align == Align::Left
    {
        return;
    }

    output.push_str("<w:pPr>");

    if let Some(style) = style {
        output.push_str(&format!(r#"<w:pStyle w:val="{style}"/>"#));
    }

    if let Some(marker) = flags.list {
        output.push_str(&format!(
            r#"<w:numPr><w:ilvl w:val="{}"/><w:numId w:val="{}"/></w:numPr>"#,
            marker.level.min(8),
            marker.num_id
        ));
    } else if let Some(level) = flags.list_cont {
        let indent = 420 * (level.min(8) as u32 + 1);

        output.push_str(&format!(r#"<w:ind w:left="{indent}"/>"#));
    }

    match align {
        Align::Center => output.push_str(r#"<w:jc w:val="center"/>"#),
        Align::Right => output.push_str(r#"<w:jc w:val="right"/>"#),
        Align::Left => {}
    }

    output.push_str("</w:pPr>");
}

fn render_inlines(
    inlines: &[Inline],
    context: &mut RenderContext,
    output: &mut String,
    force_bold: bool,
) {
    let mut index = 0;

    while index < inlines.len() {
        let inline = &inlines[index];
        let url = inline
            .link
            .as_deref()
            .map(str::trim)
            .filter(|url| !url.is_empty());

        if let Some(url) = url {
            if let Some(relationship) = context.hyperlink(url) {
                output.push_str(&format!(
                    r#"<w:hyperlink r:id="rIdLink{}" w:history="1">"#,
                    relationship + 1
                ));

                let mut cursor = index;
                while cursor < inlines.len()
                    && inlines[cursor].link.as_deref().map(str::trim) == Some(url)
                {
                    render_run(&inlines[cursor], true, force_bold, output);
                    cursor += 1;
                }

                output.push_str("</w:hyperlink>");
                index = cursor;
                continue;
            }
        }

        render_run(inline, false, force_bold, output);
        index += 1;
    }
}

fn render_run(inline: &Inline, linked: bool, force_bold: bool, output: &mut String) {
    if inline.line_break {
        output.push_str("<w:r><w:br/></w:r>");
        return;
    }

    if inline.text.is_empty() {
        return;
    }

    output.push_str("<w:r>");

    let mut properties = String::new();

    if inline.code {
        properties
            .push_str(r#"<w:rFonts w:ascii="Consolas" w:hAnsi="Consolas" w:eastAsia="宋体"/>"#);
    }

    if inline.bold || force_bold {
        properties.push_str("<w:b/><w:bCs/>");
    }

    if inline.italic {
        properties.push_str("<w:i/><w:iCs/>");
    }

    if inline.strike {
        properties.push_str("<w:strike/>");
    }

    if linked {
        properties.push_str(r#"<w:color w:val="0563C1"/>"#);
    }

    if inline.underline || linked {
        properties.push_str(r#"<w:u w:val="single"/>"#);
    }

    if inline.code {
        properties.push_str(r#"<w:shd w:val="clear" w:color="auto" w:fill="F2F2F2"/>"#);
    }

    if !properties.is_empty() {
        output.push_str("<w:rPr>");
        output.push_str(&properties);
        output.push_str("</w:rPr>");
    }

    let mut buffer = String::new();

    for value in inline.text.chars() {
        match value {
            '\n' => {
                flush_text(&mut buffer, output);
                output.push_str("<w:br/>");
            }
            '\t' => {
                flush_text(&mut buffer, output);
                output.push_str("<w:tab/>");
            }
            _ => buffer.push(value),
        }
    }

    flush_text(&mut buffer, output);
    output.push_str("</w:r>");
}

fn flush_text(buffer: &mut String, output: &mut String) {
    if buffer.is_empty() {
        return;
    }

    output.push_str(r#"<w:t xml:space="preserve">"#);
    output.push_str(&xml::escape(buffer));
    output.push_str("</w:t>");
    buffer.clear();
}

fn render_code(text: &str, context: &mut RenderContext, output: &mut String) {
    for line in text.split('\n') {
        render_paragraph(
            &[Inline::text(line)],
            Align::Left,
            Some("Code"),
            context,
            output,
            Flags::default(),
        );
    }
}

fn render_rule(output: &mut String) {
    output.push_str(
        r#"<w:p><w:pPr><w:pBdr><w:bottom w:val="single" w:sz="6" w:space="1" w:color="D0D0D0"/></w:pBdr></w:pPr></w:p>"#,
    );
}

fn render_image(
    src: &str,
    width_percent: Option<u8>,
    align: Align,
    alt: &str,
    context: &mut RenderContext,
    output: &mut String,
) {
    let Some(index) = context.image(src) else {
        return;
    };
    let Some((name, pixel_width, pixel_height)) = context
        .media(index)
        .map(|media| (media.name.clone(), media.width as u64, media.height as u64))
    else {
        return;
    };

    let percent = width_percent.unwrap_or(100).clamp(10, 100) as u64;
    let mut width_emu = CONTENT_WIDTH_EMU * percent / 100;
    let mut height_emu = width_emu
        .saturating_mul(pixel_height.max(1))
        .saturating_div(pixel_width.max(1))
        .max(1);

    // 图片高度不能超过一页正文高度，否则 Word 中会溢出页面。
    // 超出时保持宽高比，按最大高度反推宽度。
    if height_emu > CONTENT_HEIGHT_EMU {
        width_emu = width_emu
            .saturating_mul(CONTENT_HEIGHT_EMU)
            .saturating_div(height_emu)
            .max(1);
        height_emu = CONTENT_HEIGHT_EMU;
    }

    let relationship = index + 1;
    let doc_pr_id = context.next_doc_pr_id();
    let alignment = match align {
        Align::Center => "center",
        Align::Right => "right",
        Align::Left => "left",
    };
    let description = xml::escape(alt);
    let name = xml::escape(&name);

    output.push_str(&format!(
        r#"<w:p><w:pPr><w:jc w:val="{alignment}"/></w:pPr><w:r><w:drawing><wp:inline distT="0" distB="0" distL="0" distR="0"><wp:extent cx="{width_emu}" cy="{height_emu}"/><wp:effectExtent l="0" t="0" r="0" b="0"/><wp:docPr id="{doc_pr_id}" name="Picture {doc_pr_id}" descr="{description}"/><wp:cNvGraphicFramePr><a:graphicFrameLocks noChangeAspect="1"/></wp:cNvGraphicFramePr><a:graphic><a:graphicData uri="http://schemas.openxmlformats.org/drawingml/2006/picture"><pic:pic><pic:nvPicPr><pic:cNvPr id="{doc_pr_id}" name="{name}"/><pic:cNvPicPr/></pic:nvPicPr><pic:blipFill><a:blip r:embed="rIdImage{relationship}"/><a:stretch><a:fillRect/></a:stretch></pic:blipFill><pic:spPr><a:xfrm><a:off x="0" y="0"/><a:ext cx="{width_emu}" cy="{height_emu}"/></a:xfrm><a:prstGeom prst="rect"><a:avLst/></a:prstGeom></pic:spPr></pic:pic></a:graphicData></a:graphic></wp:inline></w:drawing></w:r></w:p>"#
    ));
}

fn render_table(rows: &[Vec<Vec<Block>>], context: &mut RenderContext, output: &mut String) {
    if rows.is_empty() {
        return;
    }

    let columns = rows.iter().map(|row| row.len()).max().unwrap_or(1).max(1);
    let column_width = CONTENT_WIDTH_TWIPS / columns as u64;

    output.push_str(
        r#"<w:tbl><w:tblPr><w:tblW w:w="0" w:type="auto"/><w:tblBorders><w:top w:val="single" w:sz="4" w:space="0" w:color="BFBFBF"/><w:left w:val="single" w:sz="4" w:space="0" w:color="BFBFBF"/><w:bottom w:val="single" w:sz="4" w:space="0" w:color="BFBFBF"/><w:right w:val="single" w:sz="4" w:space="0" w:color="BFBFBF"/><w:insideH w:val="single" w:sz="4" w:space="0" w:color="BFBFBF"/><w:insideV w:val="single" w:sz="4" w:space="0" w:color="BFBFBF"/></w:tblBorders><w:tblLayout w:type="autofit"/></w:tblPr><w:tblGrid>"#,
    );

    for _ in 0..columns {
        output.push_str(&format!(r#"<w:gridCol w:w="{column_width}"/>"#));
    }

    output.push_str("</w:tblGrid>");

    for (row_index, row) in rows.iter().enumerate() {
        let header = row_index == 0;
        output.push_str("<w:tr>");

        output.push_str("<w:trPr><w:cantSplit/>");

        if header {
            output.push_str("<w:tblHeader/>");
        }

        output.push_str("</w:trPr>");

        for cell_index in 0..columns {
            output.push_str(&format!(
                r#"<w:tc><w:tcPr><w:tcW w:w="{column_width}" w:type="dxa"/>"#
            ));

            if header {
                output.push_str(r#"<w:shd w:val="clear" w:color="auto" w:fill="F2F2F2"/>"#);
            }

            output.push_str("</w:tcPr>");

            match row.get(cell_index) {
                Some(blocks) if !blocks.is_empty() => {
                    render_blocks(
                        blocks,
                        context,
                        output,
                        Flags {
                            header,
                            ..Flags::default()
                        },
                    );
                }
                _ => output.push_str("<w:p/>"),
            }

            output.push_str("</w:tc>");
        }

        output.push_str("</w:tr>");
    }

    // Word 要求表格后必须有段落，否则文档结构可能被判为损坏。
    output.push_str("</w:tbl><w:p/>");
}

fn trimmed(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}
