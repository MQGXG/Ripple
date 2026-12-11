//! 导出用的中间文档模型。
//!
//! 这里只描述「可输出的文档语义」，不绑定 TipTap JSON、DOCX 或 PDF。
//! DOCX 渲染器消费该模型；未来接 PDF 时复用同一套遍历结果。

/// 段落对齐方式。`justify` 在导出时按左对齐处理。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
}

/// 行内文本片段。硬换行用 `line_break` 表示，此时 `text` 为空。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Inline {
    pub text: String,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strike: bool,
    pub code: bool,
    pub link: Option<String>,
    pub line_break: bool,
}

impl Inline {
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    pub fn line_break() -> Self {
        Self {
            line_break: true,
            ..Self::default()
        }
    }
}

/// 块级语义。列表项内部仍然是块，天然支持嵌套列表与段落。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Block {
    Heading {
        level: u8,
        inlines: Vec<Inline>,
    },
    Paragraph {
        inlines: Vec<Inline>,
        align: Align,
    },
    Quote {
        blocks: Vec<Block>,
    },
    List {
        ordered: bool,
        /// 有序列表起始编号；无序列表固定为 1。
        start: u32,
        items: Vec<Vec<Block>>,
    },
    Code {
        text: String,
    },
    Rule,
    Image {
        src: String,
        width_percent: Option<u8>,
        align: Align,
        alt: String,
    },
    Table {
        rows: Vec<Vec<Vec<Block>>>,
    },
    PageBreak,
}

/// 一次导出的完整文档。标题、作者等信息只用于封面/扉页。
#[derive(Debug, Clone, Default)]
pub struct RenderDocument {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subtitle: Option<String>,
    pub blocks: Vec<Block>,
}
