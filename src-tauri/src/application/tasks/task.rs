use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
#[allow(dead_code)]
pub enum TaskStatus {
    Pending,
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskSnapshot {
    pub id: String,
    pub kind: String,
    pub status: TaskStatus,
    pub processed: u64,
    pub total: Option<u64>,
    pub message: Option<String>,
}

#[allow(dead_code)]
impl TaskSnapshot {
    pub fn new(id: impl Into<String>, kind: impl Into<String>, total: Option<u64>) -> Self {
        Self {
            id: id.into(),
            kind: kind.into(),
            status: TaskStatus::Pending,
            processed: 0,
            total,
            message: None,
        }
    }
}
