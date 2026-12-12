#[derive(Debug, Clone)]
pub struct WriterSound {
    pub id: String,
    pub name: String,
    pub relative_path: String,
    pub hash: String,
    pub format: String,
    pub size_bytes: i64,
    pub created_at: String,
}
