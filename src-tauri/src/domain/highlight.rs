#[derive(Debug, Clone)]
pub struct Highlight {
    pub id: String,
    pub book_id: String,
    pub locator_json: String,
    pub selected_text: String,
    pub color: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}
