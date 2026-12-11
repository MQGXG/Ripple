//! DOCX 正文解析：段落、运行格式、列表属性、字段与超链接。
//!
//! 只处理 WordprocessingML 命名空间，避免公式、图表等 `m:t` / `a:t` 混入正文。

use quick_xml::events::{BytesStart, Event};
use quick_xml::name::{Namespace, ResolveResult};
use quick_xml::NsReader;

use crate::error::AppError;

use super::drawing::{capture_drawing_attr, docx_image};
use super::links::hyperlink_target;
use super::numbering::DocxNumbering;
use super::styles::DocxStyles;
use super::{attr_value, decode_text, is_tag, local_name};
use super::{DocxList, DocxParagraph, DocxRun, DocxTable, WORD_NAMESPACE};

const TOC_WARNING: &str = "目录（TOC）已跳过，未作为正文导入。";
const TEXTBOX_WARNING: &str = "文本框内容未导入，已跳过。";

pub(super) struct ParsedBody {
    pub(super) paragraphs: Vec<DocxParagraph>,
    pub(super) warnings: Vec<String>,
}

#[derive(Default)]
struct TableBuilder {
    rows: Vec<Vec<Vec<DocxParagraph>>>,
    current_row: Vec<Vec<DocxParagraph>>,
    current_cell: Option<Vec<DocxParagraph>>,
    merged: bool,
}

#[derive(Default)]
struct FieldState {
    instr: String,
    skip: bool,
    in_result: bool,
}

#[derive(Default)]
struct UnsupportedFormat {
    inline: bool,
    paragraph: bool,
    revision: bool,
    footnote: bool,
    comment: bool,
    alt_chunk: bool,
    embedded_object: bool,
    image: bool,
    graphics: bool,
}

pub(super) fn parse_document(
    xml: &str,
    relationships: &std::collections::HashMap<String, String>,
    numbering: &DocxNumbering,
    styles: &DocxStyles,
) -> Result<ParsedBody, AppError> {
    let mut reader = NsReader::from_str(xml);
    reader.config_mut().check_end_names = true;
    let mut paragraphs = Vec::new();
    let mut current: Option<DocxParagraph> = None;
    let mut current_run: Option<DocxRun> = None;
    let mut current_link: Option<String> = None;
    let mut in_text = false;
    let mut in_instr_text = false;
    let mut instr_buffer = String::new();
    let mut text_buffer = String::new();
    let mut in_run_props = false;
    let mut warnings = Vec::new();
    let mut field_stack: Vec<FieldState> = Vec::new();
    let mut simple_fields: Vec<bool> = Vec::new();
    let mut textbox_depth = 0usize;
    let mut table: Option<TableBuilder> = None;
    let mut nested_table_depth = 0usize;
    let mut drawing_depth = 0usize;
    let mut drawing_image_id: Option<String> = None;
    let mut drawing_alt = String::new();
    let mut unsupported = UnsupportedFormat::default();

    loop {
        match reader.read_resolved_event() {
            Ok((namespace, Event::Start(event))) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_tag(name, b"drawing") || is_tag(name, b"pict") {
                    if textbox_depth == 0
                        && nested_table_depth == 0
                        && !is_skipping(&field_stack, &simple_fields)
                    {
                        drawing_depth += 1;
                        drawing_image_id = None;
                        drawing_alt.clear();
                    }
                } else if drawing_depth > 0 {
                    capture_drawing_attr(name, &event, &mut drawing_image_id, &mut drawing_alt);
                }

                if !is_word_element(namespace) {
                    continue;
                }

                if is_tag(name, b"txbxContent") {
                    textbox_depth += 1;
                    push_warning(&mut warnings, TEXTBOX_WARNING);
                    continue;
                }

                if textbox_depth > 0 {
                    continue;
                }

                if nested_table_depth > 0 {
                    if is_tag(name, b"tbl") {
                        nested_table_depth += 1;
                    }

                    continue;
                }

                if is_tag(name, b"fldSimple") {
                    let skip = attr_value(&event, "instr")
                        .map(|instr| is_toc_field(&instr))
                        .unwrap_or(false);

                    if skip {
                        push_warning(&mut warnings, TOC_WARNING);
                    }

                    simple_fields.push(skip);
                    continue;
                }

                if is_skipping(&field_stack, &simple_fields) {
                    continue;
                }

                if is_tag(name, b"tbl") {
                    if table.is_some() {
                        nested_table_depth = 1;
                        push_warning(&mut warnings, "嵌套表格未导入，已跳过。");
                    } else {
                        table = Some(TableBuilder::default());
                    }

                    continue;
                }

                if table.is_some() {
                    if is_tag(name, b"tr") {
                        if let Some(builder) = table.as_mut() {
                            builder.current_row.clear();
                        }

                        continue;
                    }

                    if is_tag(name, b"tc") {
                        if let Some(builder) = table.as_mut() {
                            builder.current_cell = Some(Vec::new());
                        }

                        continue;
                    }

                    if is_tag(name, b"gridSpan") || is_tag(name, b"vMerge") {
                        mark_table_merged(name, &event, &mut table);
                        continue;
                    }
                }

                track_unsupported(
                    name,
                    &event,
                    &current_run,
                    in_run_props,
                    current_link.as_deref(),
                    &mut unsupported,
                );

                if is_tag(name, b"p") {
                    current = Some(DocxParagraph::default());
                } else if is_tag(name, b"pStyle") {
                    apply_paragraph_style(&event, &mut current);
                } else if is_tag(name, b"numId") {
                    apply_list_num_id(&event, &mut current);
                } else if is_tag(name, b"ilvl") {
                    apply_list_level(&event, &mut current);
                } else if is_tag(name, b"ind") {
                    apply_indent(&event, &mut current);
                } else if is_tag(name, b"r") {
                    current_run = Some(DocxRun {
                        link: current_link.clone(),
                        ..DocxRun::default()
                    });
                } else if is_tag(name, b"rPr") {
                    in_run_props = true;
                } else if is_tag(name, b"b") {
                    apply_toggle(&event, &mut current_run, in_run_props, Toggle::Bold);
                } else if is_tag(name, b"i") {
                    apply_toggle(&event, &mut current_run, in_run_props, Toggle::Italic);
                } else if is_tag(name, b"strike") {
                    apply_toggle(&event, &mut current_run, in_run_props, Toggle::Strike);
                } else if is_tag(name, b"t") {
                    in_text = true;
                    text_buffer.clear();
                } else if is_tag(name, b"instrText") {
                    in_instr_text = true;
                    instr_buffer.clear();
                } else if is_tag(name, b"hyperlink") {
                    current_link = hyperlink_target(&event, relationships, &mut warnings);
                }
            }
            Ok((namespace, Event::Empty(event))) => {
                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if drawing_depth > 0 {
                    capture_drawing_attr(name, &event, &mut drawing_image_id, &mut drawing_alt);
                }

                if !is_word_element(namespace) {
                    continue;
                }

                if textbox_depth > 0 {
                    continue;
                }

                if nested_table_depth > 0 {
                    continue;
                }

                if table.is_some() && (is_tag(name, b"gridSpan") || is_tag(name, b"vMerge")) {
                    mark_table_merged(name, &event, &mut table);
                    continue;
                }

                if is_tag(name, b"fldChar") {
                    apply_field_char(&event, &mut field_stack, &mut warnings);
                    continue;
                }

                if is_skipping(&field_stack, &simple_fields) {
                    continue;
                }

                if is_tag(name, b"drawing") || is_tag(name, b"pict") {
                    unsupported.graphics = true;
                    continue;
                }

                track_unsupported(
                    name,
                    &event,
                    &current_run,
                    in_run_props,
                    current_link.as_deref(),
                    &mut unsupported,
                );

                if is_tag(name, b"pStyle") {
                    apply_paragraph_style(&event, &mut current);
                } else if is_tag(name, b"numId") {
                    apply_list_num_id(&event, &mut current);
                } else if is_tag(name, b"ilvl") {
                    apply_list_level(&event, &mut current);
                } else if is_tag(name, b"ind") {
                    apply_indent(&event, &mut current);
                } else if is_tag(name, b"b") {
                    apply_toggle(&event, &mut current_run, in_run_props, Toggle::Bold);
                } else if is_tag(name, b"i") {
                    apply_toggle(&event, &mut current_run, in_run_props, Toggle::Italic);
                } else if is_tag(name, b"strike") {
                    apply_toggle(&event, &mut current_run, in_run_props, Toggle::Strike);
                } else if is_tag(name, b"br") {
                    append_text(&mut current_run, &mut current, "\n");
                } else if is_tag(name, b"tab") {
                    append_text(&mut current_run, &mut current, "\t");
                }
            }
            Ok((_, Event::Text(text))) => {
                if in_instr_text {
                    instr_buffer.push_str(&decode_text(&text));
                } else if in_text
                    && textbox_depth == 0
                    && !is_skipping(&field_stack, &simple_fields)
                {
                    text_buffer.push_str(&decode_text(&text));
                }
            }
            Ok((namespace, Event::End(event))) => {
                if !is_word_element(namespace) {
                    continue;
                }

                let event_name = event.name();
                let name = local_name(event_name.as_ref());

                if is_tag(name, b"txbxContent") {
                    textbox_depth = textbox_depth.saturating_sub(1);
                    continue;
                }

                if textbox_depth > 0 {
                    continue;
                }

                if nested_table_depth > 0 {
                    if is_tag(name, b"tbl") {
                        nested_table_depth = nested_table_depth.saturating_sub(1);
                    }

                    continue;
                }

                if is_tag(name, b"fldSimple") {
                    simple_fields.pop();
                    continue;
                }

                if is_skipping(&field_stack, &simple_fields) {
                    continue;
                }

                if is_tag(name, b"drawing") || is_tag(name, b"pict") {
                    if drawing_depth > 0 {
                        drawing_depth -= 1;

                        if drawing_depth == 0 {
                            finish_drawing(
                                &mut drawing_image_id,
                                &mut drawing_alt,
                                relationships,
                                &mut current,
                                &mut unsupported,
                            );
                        }
                    }

                    continue;
                }

                if is_tag(name, b"tbl") {
                    if let Some(builder) = table.take() {
                        if builder.merged {
                            push_warning(
                                &mut warnings,
                                "表格中的合并单元格未保留，已按普通单元格导入。",
                            );
                        }

                        if !builder.rows.is_empty() {
                            paragraphs.push(DocxParagraph {
                                table: Some(Box::new(DocxTable { rows: builder.rows })),
                                ..DocxParagraph::default()
                            });
                        }
                    }

                    continue;
                }

                if table.is_some() {
                    if is_tag(name, b"tr") {
                        if let Some(builder) = table.as_mut() {
                            let row = std::mem::take(&mut builder.current_row);

                            if !row.is_empty() {
                                builder.rows.push(row);
                            }
                        }

                        continue;
                    }

                    if is_tag(name, b"tc") {
                        if let Some(builder) = table.as_mut() {
                            if let Some(cell) = builder.current_cell.take() {
                                builder.current_row.push(cell);
                            }
                        }

                        continue;
                    }
                }

                if is_tag(name, b"t") {
                    if !text_buffer.is_empty() {
                        append_text(&mut current_run, &mut current, &text_buffer);
                    }

                    text_buffer.clear();
                    in_text = false;
                } else if is_tag(name, b"instrText") {
                    if !instr_buffer.is_empty() {
                        if let Some(field) = field_stack.last_mut() {
                            field.instr.push_str(&instr_buffer);
                        }
                    }

                    instr_buffer.clear();
                    in_instr_text = false;
                } else if is_tag(name, b"r") {
                    if let Some(run) = current_run.take() {
                        if let Some(paragraph) = current.as_mut() {
                            if !run.text.is_empty() {
                                paragraph.text.push_str(&run.text);
                                paragraph.runs.push(run);
                            }
                        }
                    }
                } else if is_tag(name, b"rPr") {
                    in_run_props = false;
                } else if is_tag(name, b"hyperlink") {
                    current_link = None;
                } else if is_tag(name, b"p") {
                    if let Some(mut paragraph) = current.take() {
                        paragraph.text = paragraph.text.trim().to_string();

                        if !paragraph.text.is_empty() || paragraph.image.is_some() {
                            if let Some(style_id) = paragraph.style.as_deref() {
                                paragraph.style_name = styles.name(style_id).map(str::to_string);
                                paragraph.outline_level = styles.outline_level(style_id);
                            }

                            if let Some(num_id) = paragraph.num_id.as_deref() {
                                paragraph.list = Some(DocxList {
                                    ordered: numbering.is_ordered(num_id, paragraph.list_level),
                                    level: paragraph.list_level,
                                    start: numbering.start(num_id, paragraph.list_level),
                                });
                            }

                            if let Some(builder) = table.as_mut() {
                                if let Some(cell) = builder.current_cell.as_mut() {
                                    cell.push(paragraph);
                                    continue;
                                }
                            }

                            paragraphs.push(paragraph);
                        }
                    }
                }
            }
            Ok((_, Event::Eof)) => break,
            Ok(_) => {}
            Err(error) => {
                return Err(super::parse_error(format!(
                    "解析 word/document.xml 失败：{error}"
                )));
            }
        }
    }

    if in_text || current.is_some() {
        return Err(super::parse_error(
            "解析 word/document.xml 失败：文档结构未闭合",
        ));
    }

    if unsupported.revision {
        push_warning(
            &mut warnings,
            "修订标记已按当前显示内容导入，删除的内容不会恢复。",
        );
    }

    if unsupported.footnote {
        push_warning(&mut warnings, "脚注 / 尾注未导入。");
    }

    if unsupported.comment {
        push_warning(&mut warnings, "批注未导入。");
    }

    if unsupported.alt_chunk {
        push_warning(&mut warnings, "嵌入 HTML（altChunk）未导入。");
    }

    if unsupported.embedded_object {
        push_warning(&mut warnings, "嵌入对象（OLE）未导入。");
    }

    if unsupported.image {
        push_warning(&mut warnings, "部分图片格式不受支持或关系缺失，已跳过。");
    }

    if unsupported.graphics {
        push_warning(&mut warnings, "部分图形对象（图表 / SmartArt 等）未导入。");
    }

    if unsupported.inline {
        push_warning(
            &mut warnings,
            "部分行内格式（下划线、上标 / 下标、颜色、字号或高亮）未保留。",
        );
    }

    if unsupported.paragraph {
        push_warning(&mut warnings, "部分段落格式（对齐、缩进或间距）未保留。");
    }

    Ok(ParsedBody {
        paragraphs,
        warnings,
    })
}

fn finish_drawing(
    drawing_image_id: &mut Option<String>,
    drawing_alt: &mut String,
    relationships: &std::collections::HashMap<String, String>,
    current: &mut Option<DocxParagraph>,
    unsupported: &mut UnsupportedFormat,
) {
    let Some(id) = drawing_image_id.take() else {
        unsupported.graphics = true;
        drawing_alt.clear();
        return;
    };

    match docx_image(&id, drawing_alt, relationships) {
        Some(image) => {
            if let Some(paragraph) = current.as_mut() {
                if paragraph.image.is_none() {
                    paragraph.image = Some(image);
                } else {
                    unsupported.graphics = true;
                }
            }
        }
        None => unsupported.image = true,
    }

    drawing_alt.clear();
}

fn apply_field_char(
    event: &BytesStart<'_>,
    field_stack: &mut Vec<FieldState>,
    warnings: &mut Vec<String>,
) {
    match attr_value(event, "fldCharType").as_deref() {
        Some("begin") => field_stack.push(FieldState::default()),
        Some("separate") => {
            if let Some(field) = field_stack.last_mut() {
                field.in_result = true;
                field.skip = is_toc_field(&field.instr);

                if field.skip {
                    push_warning(warnings, TOC_WARNING);
                }
            }
        }
        Some("end") => {
            field_stack.pop();
        }
        _ => {}
    }
}

fn is_toc_field(instr: &str) -> bool {
    instr
        .split_whitespace()
        .next()
        .map(|token| token.eq_ignore_ascii_case("TOC"))
        .unwrap_or(false)
}

fn mark_table_merged(name: &[u8], event: &BytesStart<'_>, table: &mut Option<TableBuilder>) {
    let Some(builder) = table.as_mut() else {
        return;
    };

    if is_tag(name, b"vMerge") {
        builder.merged = true;
        return;
    }

    if attr_value(event, "val")
        .and_then(|value| value.parse::<u32>().ok())
        .is_some_and(|span| span > 1)
    {
        builder.merged = true;
    }
}

fn is_skipping(field_stack: &[FieldState], simple_fields: &[bool]) -> bool {
    simple_fields.iter().any(|skip| *skip)
        || field_stack
            .iter()
            .any(|field| field.in_result && field.skip)
}

fn track_unsupported(
    name: &[u8],
    event: &BytesStart<'_>,
    current_run: &Option<DocxRun>,
    in_run_props: bool,
    current_link: Option<&str>,
    unsupported: &mut UnsupportedFormat,
) {
    if (is_tag(name, b"ins") || is_tag(name, b"del")) && !in_run_props {
        unsupported.revision = true;
        return;
    }

    if is_tag(name, b"footnoteReference") || is_tag(name, b"endnoteReference") {
        unsupported.footnote = true;
        return;
    }

    if is_tag(name, b"commentReference")
        || is_tag(name, b"commentRangeStart")
        || is_tag(name, b"commentRangeEnd")
    {
        unsupported.comment = true;
        return;
    }

    if is_tag(name, b"altChunk") {
        unsupported.alt_chunk = true;
        return;
    }

    if is_tag(name, b"object") {
        unsupported.embedded_object = true;
        return;
    }

    if is_tag(name, b"u") {
        if current_link.is_none() {
            unsupported.inline = true;
        }
        return;
    }

    if is_tag(name, b"vertAlign") || is_tag(name, b"highlight") {
        unsupported.inline = true;
        return;
    }

    if is_tag(name, b"color") || is_tag(name, b"sz") || is_tag(name, b"szCs") {
        if current_link.is_none() {
            unsupported.inline = true;
        }
        return;
    }

    if is_tag(name, b"shd") {
        if current_run.is_some() || in_run_props {
            unsupported.inline = true;
        } else {
            unsupported.paragraph = true;
        }
        return;
    }

    if is_tag(name, b"jc") {
        match attr_value(event, "val").as_deref() {
            Some("left") | Some("start") | None => {}
            _ => unsupported.paragraph = true,
        }
        return;
    }

    if is_tag(name, b"spacing") {
        if in_run_props {
            unsupported.inline = true;
        } else {
            unsupported.paragraph = true;
        }
        return;
    }

    if is_tag(name, b"ind") {
        unsupported.paragraph = true;
    }
}

fn apply_paragraph_style(event: &BytesStart<'_>, paragraph: &mut Option<DocxParagraph>) {
    if let Some(style) = attr_value(event, "val") {
        if let Some(paragraph) = paragraph.as_mut() {
            paragraph.style = Some(style);
        }
    }
}

fn apply_list_num_id(event: &BytesStart<'_>, paragraph: &mut Option<DocxParagraph>) {
    if let Some(value) = attr_value(event, "val") {
        if let Some(paragraph) = paragraph.as_mut() {
            paragraph.num_id = Some(value);
        }
    }
}

fn apply_list_level(event: &BytesStart<'_>, paragraph: &mut Option<DocxParagraph>) {
    if let Some(level) = attr_value(event, "val").and_then(|value| value.parse::<u8>().ok()) {
        if let Some(paragraph) = paragraph.as_mut() {
            paragraph.list_level = level.min(8);
        }
    }
}

fn apply_indent(event: &BytesStart<'_>, paragraph: &mut Option<DocxParagraph>) {
    let value = attr_value(event, "left").or_else(|| attr_value(event, "start"));

    if let Some(value) = value.and_then(|value| value.parse::<i64>().ok()) {
        if let Some(paragraph) = paragraph.as_mut() {
            paragraph.left_indent = Some(value.max(0) as u32);
        }
    }
}

enum Toggle {
    Bold,
    Italic,
    Strike,
}

fn apply_toggle(
    event: &BytesStart<'_>,
    run: &mut Option<DocxRun>,
    in_run_props: bool,
    toggle: Toggle,
) {
    if !in_run_props {
        return;
    }

    let enabled = toggle_enabled(event);

    if let Some(run) = run.as_mut() {
        match toggle {
            Toggle::Bold => run.bold = enabled,
            Toggle::Italic => run.italic = enabled,
            Toggle::Strike => run.strike = enabled,
        }
    }
}

fn toggle_enabled(event: &BytesStart<'_>) -> bool {
    match attr_value(event, "val") {
        Some(value) => !matches!(
            value.trim().to_ascii_lowercase().as_str(),
            "0" | "false" | "off" | "no"
        ),
        None => true,
    }
}

fn append_text(run: &mut Option<DocxRun>, paragraph: &mut Option<DocxParagraph>, value: &str) {
    if let Some(run) = run.as_mut() {
        run.text.push_str(value);
        return;
    }

    if let Some(paragraph) = paragraph.as_mut() {
        paragraph.text.push_str(value);
    }
}

fn is_word_element(namespace: ResolveResult<'_>) -> bool {
    matches!(namespace, ResolveResult::Bound(Namespace(uri)) if uri == WORD_NAMESPACE)
}

fn push_warning(warnings: &mut Vec<String>, message: impl Into<String>) {
    let message = message.into();

    if !warnings.contains(&message) {
        warnings.push(message);
    }
}
