#[derive(Debug, Clone)]
pub struct BookGroup {
    pub id: String,
    pub name: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone)]
pub struct BookGroupSummary {
    pub group: BookGroup,
    pub book_count: i64,
}
