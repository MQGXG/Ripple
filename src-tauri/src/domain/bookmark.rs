#[derive(Debug, Clone)]
pub struct Bookmark {
    pub id: String,
    pub book_id: String,
    pub locator_json: String,
    pub label: Option<String>,
    pub created_at: String,
    pub deleted_at: Option<String>,
}
