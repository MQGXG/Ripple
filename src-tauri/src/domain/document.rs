use serde_json::Value;

/// 合法空 TipTap 文档。不要用 `{}` 作为默认内容。
pub const EMPTY_DOCUMENT_JSON: &str = r#"{"type":"doc","content":[]}"#;

#[derive(Debug, Clone)]
pub struct DocumentFolder {
    pub id: String,
    pub work_id: Option<String>,
    pub parent_id: Option<String>,
    pub name: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct DocumentFolderSummary {
    pub folder: DocumentFolder,
    pub document_count: i64,
}

#[derive(Debug, Clone)]
pub struct Document {
    pub id: String,
    pub work_id: Option<String>,
    pub folder_id: Option<String>,
    pub title: String,
    pub content_json: String,
    pub content_text: String,
    pub word_count: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct DocumentSummary {
    pub id: String,
    pub work_id: Option<String>,
    pub folder_id: Option<String>,
    pub title: String,
    pub preview: String,
    pub word_count: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentStatus {
    Active,
    Deleted,
}

#[derive(Debug, Clone)]
pub struct DocumentVersion {
    pub id: String,
    pub document_id: String,
    pub version_number: i64,
    pub content_json: String,
    pub content_text: String,
    pub change_summary: Option<String>,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct DocumentVersionSummary {
    pub id: String,
    pub document_id: String,
    pub version_number: i64,
    pub is_auto: bool,
    pub change_summary: Option<String>,
    pub preview: String,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct DocumentAsset {
    pub id: String,
    pub document_id: String,
    pub relative_path: String,
    pub mime_type: Option<String>,
    pub created_at: String,
}

/// 从 TipTap JSON 提取纯文本，供 `content_text` 与搜索使用。
pub fn document_text(value: &Value) -> String {
    let mut output = String::new();
    walk_node(value, &mut output);
    output.trim_end().to_string()
}

/// 混合中文字数统计：CJK 逐字计数，连续字母 / 数字串按 1 个词，忽略空白与标点。
pub fn count_words(text: &str) -> i64 {
    let mut count = 0i64;
    let mut in_word = false;

    for ch in text.chars() {
        if is_cjk(ch) {
            if in_word {
                count += 1;
                in_word = false;
            }
            count += 1;
        } else if ch.is_alphanumeric() {
            in_word = true;
        } else if in_word {
            count += 1;
            in_word = false;
        }
    }

    if in_word {
        count += 1;
    }

    count
}

fn walk_node(node: &Value, output: &mut String) {
    if let Some(text) = node.get("text").and_then(Value::as_str) {
        output.push_str(text);
    }

    match node.get("type").and_then(Value::as_str) {
        Some("hardBreak") => output.push('\n'),
        Some("image") => {
            if let Some(alt) = node
                .get("attrs")
                .and_then(|attrs| attrs.get("alt"))
                .and_then(Value::as_str)
            {
                output.push_str(alt);
            }
        }
        _ => {}
    }

    if let Some(children) = node.get("content").and_then(Value::as_array) {
        for child in children {
            walk_node(child, output);
        }
    }

    if is_block(node) && !output.ends_with('\n') {
        output.push('\n');
    }
}

fn is_block(node: &Value) -> bool {
    matches!(
        node.get("type").and_then(Value::as_str),
        Some(
            "doc"
                | "paragraph"
                | "heading"
                | "blockquote"
                | "bulletList"
                | "orderedList"
                | "listItem"
                | "codeBlock"
                | "horizontalRule"
        )
    )
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch,
        '\u{3040}'..='\u{30ff}'
            | '\u{3400}'..='\u{4dbf}'
            | '\u{4e00}'..='\u{9fff}'
            | '\u{f900}'..='\u{faff}'
            | '\u{ac00}'..='\u{d7af}'
            | '\u{20000}'..='\u{2fa1f}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn extracts_text_from_blocks_and_marks() {
        let content = json!({
            "type": "doc",
            "content": [
                {
                    "type": "heading",
                    "attrs": { "level": 1 },
                    "content": [{ "type": "text", "text": "标题" }]
                },
                {
                    "type": "paragraph",
                    "content": [
                        { "type": "text", "text": "粗体", "marks": [{ "type": "bold" }] },
                        { "type": "text", "text": "正文" }
                    ]
                },
                {
                    "type": "bulletList",
                    "content": [
                        {
                            "type": "listItem",
                            "content": [
                                {
                                    "type": "paragraph",
                                    "content": [{ "type": "text", "text": "列表项" }]
                                }
                            ]
                        }
                    ]
                },
                { "type": "horizontalRule" },
                { "type": "image", "attrs": { "src": "attachments/a.png", "alt": "图片说明" } }
            ]
        });

        let text = document_text(&content);
        assert!(text.contains("标题"));
        assert!(text.contains("粗体正文"));
        assert!(text.contains("列表项"));
        assert!(text.contains("图片说明"));
    }

    #[test]
    fn extracts_empty_document() {
        let content = json!({ "type": "doc", "content": [] });
        assert_eq!(document_text(&content), "");
    }

    #[test]
    fn counts_mixed_chinese_and_english() {
        assert_eq!(count_words("观澜 Ripple 写作"), 5);
        assert_eq!(count_words("你好，世界！"), 4);
        assert_eq!(count_words("hello-world 2026"), 3);
        assert_eq!(count_words("   "), 0);
    }
}
