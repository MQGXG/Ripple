#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct BookChapter {
    pub id: String,
    pub book_id: String,
    pub parent_id: Option<String>,
    pub title: String,
    pub href: Option<String>,
    pub order_index: i64,
}
