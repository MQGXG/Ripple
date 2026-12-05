#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct BookFile {
    pub id: String,
    pub book_id: String,
    pub relative_path: String,
    pub original_filename: String,
    pub file_format: String,
    pub mime_type: Option<String>,
    pub file_size: i64,
    pub file_hash: String,
    pub imported_at: String,
}
