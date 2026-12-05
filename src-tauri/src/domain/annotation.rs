#[derive(Debug, Clone)]
pub struct Annotation {
    pub id: String,
    pub highlight_id: String,
    pub book_id: String,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}
