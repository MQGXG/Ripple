#[derive(Debug, Clone)]
pub struct Memo {
    pub id: String,
    pub title: String,
    pub content_json: String,
    pub content_text: String,
    pub word_count: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

/// 列表使用的轻量记录：只带标题与正文预览，不返回完整内容。
#[derive(Debug, Clone)]
pub struct MemoSummary {
    pub id: String,
    pub title: String,
    pub preview: String,
    pub word_count: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MemoListPage {
    pub items: Vec<MemoSummary>,
    pub total: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoStatus {
    Active,
    Deleted,
}
