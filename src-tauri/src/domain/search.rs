/// 全局搜索结果。由 infrastructure 层查询生成，application 层只做编排与校验。
#[derive(Debug, Clone)]
pub struct SearchResult {
    pub kind: String,
    pub id: String,
    pub title: String,
    pub snippet: String,
    pub match_count: Option<i64>,
    pub book_id: Option<String>,
    pub work_id: Option<String>,
    pub document_id: Option<String>,
}
