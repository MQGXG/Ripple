#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReaderNote {
    pub id: String,
    pub book_id: String,
    pub locator_json: String,
    pub quote: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}
