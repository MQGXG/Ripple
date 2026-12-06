#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TermHighlight {
    pub id: String,
    pub book_id: Option<String>,
    pub color: String,
    pub terms: Vec<String>,
    pub created_at: String,
    pub updated_at: String,
}
