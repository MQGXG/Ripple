#[derive(Debug, Clone)]
pub struct WriterWork {
    pub id: String,
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub cover_path: Option<String>,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}

#[derive(Debug, Clone)]
pub struct WriterWorkSummary {
    pub work: WriterWork,
    pub volume_count: i64,
    pub chapter_count: i64,
    pub word_count: i64,
}
