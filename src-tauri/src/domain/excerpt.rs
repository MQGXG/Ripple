use crate::domain::citation::CitedNote;

#[derive(Debug, Clone)]
pub struct Excerpt {
    pub id: String,
    pub book_id: Option<String>,
    pub document_id: Option<String>,
    pub chapter_id: Option<String>,
    pub locator_json: Option<String>,
    pub content: String,
    pub note: Option<String>,
    pub book_title: Option<String>,
    pub book_format: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub tags: Vec<crate::domain::tag::Tag>,
    pub cited_by: Vec<CitedNote>,
}
