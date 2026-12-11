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
    pub sort_order: i64,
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
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

/// 首页「继续写作」使用的最近章节：带作品标题，避免前端再拼一次查询。
#[derive(Debug, Clone)]
pub struct RecentDocument {
    pub id: String,
    pub work_id: String,
    pub work_title: String,
    pub title: String,
    pub preview: String,
    pub word_count: i64,
    pub updated_at: String,
}

/// 长作品目录的轻量节点：只包含侧栏需要的字段，不返回正文预览。
#[derive(Debug, Clone)]
pub struct DocumentTreeItem {
    pub id: String,
    pub work_id: String,
    pub folder_id: Option<String>,
    pub title: String,
    pub sort_order: i64,
    pub word_count: i64,
    pub created_at: String,
    pub updated_at: String,
}

/// 大纲列表项。`category` 取 `outline_kind`，被角色绑定的文档统一归为 `character`。
#[derive(Debug, Clone)]
pub struct OutlineDocument {
    pub id: String,
    pub work_id: String,
    pub title: String,
    pub category: String,
    pub word_count: i64,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentStatus {
    Active,
    Deleted,
}

/// 文档在列表中的归属范围：章节（`outline_kind IS NULL`）或大纲（`outline_kind IS NOT NULL`）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocumentScope {
    Chapter,
    Outline,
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

/// 中文字数统计：按非空白字符计数，标点、数字和字母都各算 1 个字。
/// 这是参考写作软件“本章字数”的口径，不再把连续英文 / 数字串压成 1 个词。
pub fn count_words(text: &str) -> i64 {
    text.chars().filter(|ch| !ch.is_whitespace()).count() as i64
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
        assert_eq!(count_words("观澜 Ripple 写作"), 10);
        assert_eq!(count_words("你好，世界！"), 6);
        assert_eq!(count_words("hello-world 2026"), 15);
        assert_eq!(count_words("   "), 0);
    }
}
