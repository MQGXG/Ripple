//! TipTap JSON → 导出中间模型。
//!
//! 解析器只做语义转换，不负责落盘；未知节点记录 warning 后跳过，
//! 避免因为编辑器新增节点导致整篇导出失败。

use serde_json::Value;

use crate::domain::document_render::{Align, Block, Inline};

pub struct ParsedTiptap {
    pub blocks: Vec<Block>,
    pub warnings: Vec<String>,
}

/// 解析 `{ type: "doc", content: [...] }`。
///
/// `heading_offset` 用于整本导出：章节标题已占用 Heading 1，
/// 正文标题整体顺延一级，避免 Word 大纲层级冲突。
pub fn parse_document(value: &Value, heading_offset: u8) -> ParsedTiptap {
    let mut context = ParseContext {
        heading_offset,
        warnings: Vec::new(),
    };
    let mut blocks = Vec::new();

    if value.get("type").and_then(Value::as_str) == Some("doc") {
        if let Some(content) = value.get("content").and_then(Value::as_array) {
            for node in content {
                blocks.extend(context.parse_block(node));
            }
        } else {
            context.warn("文档缺少正文节点");
        }
    } else {
        context.warn("内容不是有效的 TipTap 文档");
    }

    ParsedTiptap {
        blocks,
        warnings: context.warnings,
    }
}

struct ParseContext {
    heading_offset: u8,
    warnings: Vec<String>,
}

impl ParseContext {
    fn warn(&mut self, message: impl Into<String>) {
        let message = message.into();

        if !self.warnings.iter().any(|item| item == &message) {
            self.warnings.push(message);
        }
    }

    fn parse_block(&mut self, node: &Value) -> Vec<Block> {
        let kind = node.get("type").and_then(Value::as_str).unwrap_or_default();

        match kind {
            "paragraph" => vec![Block::Paragraph {
                inlines: self.parse_inlines(node),
                align: parse_align(node),
            }],
            "heading" => {
                let level = node
                    .get("attrs")
                    .and_then(|attrs| attrs.get("level"))
                    .and_then(Value::as_u64)
                    .unwrap_or(1)
                    .clamp(1, 6) as u8;

                vec![Block::Heading {
                    level: (level + self.heading_offset).min(6),
                    inlines: self.parse_inlines(node),
                }]
            }
            "blockquote" => vec![Block::Quote {
                blocks: self.parse_children(node),
            }],
            "bulletList" => vec![self.parse_list(node, false)],
            "orderedList" => vec![self.parse_list(node, true)],
            // 任务列表暂不支持勾选状态，按普通无序列表导出。
            "taskList" => {
                self.warn("任务列表的勾选状态暂不支持 DOCX 导出，已按普通列表导出");
                vec![self.parse_list(node, false)]
            }
            "codeBlock" => vec![Block::Code {
                text: collect_text(node),
            }],
            "horizontalRule" => vec![Block::Rule],
            "image" => self.parse_image(node),
            "table" => self.parse_table(node),
            "hardBreak" => vec![Block::Paragraph {
                inlines: vec![Inline::line_break()],
                align: Align::Left,
            }],
            "" => {
                self.warn("发现缺少类型的节点，已跳过");
                Vec::new()
            }
            other => {
                self.warn(format!("节点「{other}」暂不支持 DOCX 导出，已跳过"));
                Vec::new()
            }
        }
    }

    fn parse_children(&mut self, node: &Value) -> Vec<Block> {
        let mut blocks = Vec::new();

        if let Some(content) = node.get("content").and_then(Value::as_array) {
            for child in content {
                blocks.extend(self.parse_block(child));
            }
        }

        blocks
    }

    fn parse_list(&mut self, node: &Value, ordered: bool) -> Block {
        let mut items = Vec::new();

        if let Some(content) = node.get("content").and_then(Value::as_array) {
            for item in content {
                items.push(self.parse_children(item));
            }
        }

        let start = if ordered {
            node.get("attrs")
                .and_then(|attrs| attrs.get("start"))
                .and_then(Value::as_u64)
                .unwrap_or(1)
                .clamp(1, 100_000) as u32
        } else {
            1
        };

        Block::List {
            ordered,
            start,
            items,
        }
    }

    fn parse_image(&mut self, node: &Value) -> Vec<Block> {
        let attrs = node.get("attrs");
        let src = attrs
            .and_then(|value| value.get("src"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .trim();

        if src.is_empty() {
            self.warn("图片缺少地址，已跳过");
            return Vec::new();
        }

        let width_percent = attrs
            .and_then(|value| value.get("width"))
            .and_then(Value::as_f64)
            .filter(|value| *value > 0.0)
            .map(|value| value.round().clamp(10.0, 100.0) as u8);

        let align = attrs
            .and_then(|value| value.get("align"))
            .and_then(Value::as_str)
            .map(|value| match value {
                "center" => Align::Center,
                "right" => Align::Right,
                _ => Align::Left,
            })
            .unwrap_or(Align::Center);

        let alt = attrs
            .and_then(|value| value.get("alt"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        vec![Block::Image {
            src: src.to_string(),
            width_percent,
            align,
            alt,
        }]
    }

    fn parse_table(&mut self, node: &Value) -> Vec<Block> {
        let mut rows = Vec::new();

        if let Some(content) = node.get("content").and_then(Value::as_array) {
            for row in content {
                let mut cells = Vec::new();

                if let Some(row_content) = row.get("content").and_then(Value::as_array) {
                    for cell in row_content {
                        if has_merged_cell(cell) {
                            self.warn("表格中的合并单元格暂不支持 DOCX 导出，已按普通单元格导出");
                        }

                        cells.push(self.parse_children(cell));
                    }
                }

                rows.push(cells);
            }
        }

        vec![Block::Table { rows }]
    }

    fn parse_inlines(&mut self, node: &Value) -> Vec<Inline> {
        let mut inlines = Vec::new();

        if let Some(content) = node.get("content").and_then(Value::as_array) {
            for child in content {
                let kind = child
                    .get("type")
                    .and_then(Value::as_str)
                    .unwrap_or_default();

                match kind {
                    "text" => {
                        let text = child
                            .get("text")
                            .and_then(Value::as_str)
                            .unwrap_or_default();
                        inlines.push(self.text_inline(text, child));
                    }
                    "hardBreak" => inlines.push(Inline::line_break()),
                    "image" => {
                        self.warn("段落内的行内图片暂不支持 DOCX 导出，已跳过");
                    }
                    other => {
                        self.warn(format!("行内节点「{other}」暂不支持 DOCX 导出，已跳过"));
                    }
                }
            }
        }

        inlines
    }

    fn text_inline(&mut self, text: &str, node: &Value) -> Inline {
        let mut inline = Inline::text(text);

        if let Some(marks) = node.get("marks").and_then(Value::as_array) {
            for mark in marks {
                let kind = mark.get("type").and_then(Value::as_str).unwrap_or_default();

                match kind {
                    "bold" => inline.bold = true,
                    "italic" => inline.italic = true,
                    "underline" => inline.underline = true,
                    "strike" => inline.strike = true,
                    "code" => inline.code = true,
                    "link" => {
                        inline.link = mark
                            .get("attrs")
                            .and_then(|attrs| attrs.get("href"))
                            .and_then(Value::as_str)
                            .map(str::to_string);
                    }
                    other => self.warn(format!("标记「{other}」暂不支持 DOCX 导出，已忽略")),
                }
            }
        }

        inline
    }
}

fn parse_align(node: &Value) -> Align {
    match node
        .get("attrs")
        .and_then(|attrs| attrs.get("textAlign"))
        .and_then(Value::as_str)
    {
        Some("center") => Align::Center,
        Some("right") => Align::Right,
        _ => Align::Left,
    }
}

fn has_merged_cell(cell: &Value) -> bool {
    let attrs = match cell.get("attrs") {
        Some(attrs) => attrs,
        None => return false,
    };

    let colspan = attrs.get("colspan").and_then(Value::as_u64).unwrap_or(1);
    let rowspan = attrs.get("rowspan").and_then(Value::as_u64).unwrap_or(1);

    colspan > 1 || rowspan > 1
}

/// 收集节点内所有文本，用于代码块。硬换行按换行符处理。
fn collect_text(node: &Value) -> String {
    let mut text = String::new();

    match node.get("type").and_then(Value::as_str) {
        Some("text") => {
            if let Some(value) = node.get("text").and_then(Value::as_str) {
                text.push_str(value);
            }
        }
        Some("hardBreak") => text.push('\n'),
        _ => {
            if let Some(content) = node.get("content").and_then(Value::as_array) {
                for child in content {
                    text.push_str(&collect_text(child));
                }
            }
        }
    }

    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parses_basic_blocks() {
        let value = json!({
            "type": "doc",
            "content": [
                { "type": "heading", "attrs": { "level": 1 }, "content": [{ "type": "text", "text": "标题" }] },
                { "type": "paragraph", "content": [
                    { "type": "text", "text": "加粗", "marks": [{ "type": "bold" }] },
                    { "type": "hardBreak" },
                    { "type": "text", "text": "链接", "marks": [{ "type": "link", "attrs": { "href": "https://example.com" } }] }
                ] }
            ]
        });

        let parsed = parse_document(&value, 1);

        assert_eq!(parsed.blocks.len(), 2);
        assert!(parsed.warnings.is_empty());

        match &parsed.blocks[0] {
            Block::Heading { level, inlines } => {
                assert_eq!(*level, 2);
                assert_eq!(inlines[0].text, "标题");
            }
            _ => panic!("expected heading"),
        }
    }

    #[test]
    fn reports_unknown_nodes() {
        let value = json!({
            "type": "doc",
            "content": [{ "type": "mystery", "content": [] }]
        });

        let parsed = parse_document(&value, 0);

        assert!(parsed.blocks.is_empty());
        assert_eq!(parsed.warnings.len(), 1);
        assert!(parsed.warnings[0].contains("mystery"));
    }

    #[test]
    fn parses_lists_and_tables() {
        let value = json!({
            "type": "doc",
            "content": [
                {
                    "type": "orderedList",
                    "content": [{
                        "type": "listItem",
                        "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "一" }] }]
                    }]
                },
                {
                    "type": "table",
                    "content": [{
                        "type": "tableRow",
                        "content": [{
                            "type": "tableCell",
                            "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "格" }] }]
                        }]
                    }]
                }
            ]
        });

        let parsed = parse_document(&value, 0);

        assert_eq!(parsed.blocks.len(), 2);
        assert!(matches!(
            &parsed.blocks[0],
            Block::List { ordered: true, .. }
        ));
        assert!(matches!(&parsed.blocks[1], Block::Table { rows } if rows.len() == 1));
    }
}
