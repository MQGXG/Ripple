#[derive(Debug, Clone)]
pub struct PendingCleanup {
    pub id: String,
    pub relative_path: String,
    pub reason: Option<String>,
    pub attempts: i64,
    pub last_error: Option<String>,
    pub created_at: String,
}
