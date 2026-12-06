use crate::domain::citation::CitedExcerpt;
use crate::domain::tag::Tag;

#[derive(Debug, Clone)]
pub struct Note {
    pub id: String,
    pub title: Option<String>,
    pub content: String,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub tags: Vec<Tag>,
    pub citations: Vec<CitedExcerpt>,
}
