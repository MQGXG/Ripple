#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitedExcerpt {
    pub id: String,
    pub book_id: Option<String>,
    pub locator_json: Option<String>,
    pub content: String,
    pub book_title: Option<String>,
    pub book_format: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CitedNote {
    pub id: String,
    pub title: Option<String>,
}
