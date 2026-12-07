use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::application::import::ImportProgress;
use crate::application::import_task::TaskSink;
use crate::error::AppError;

use super::{TASK_COMPLETED, TASK_FAILED, TASK_PROGRESS};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskProgressEvent {
    pub task_id: String,
    pub kind: String,
    pub processed: u64,
    pub total: Option<u64>,
    pub message: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskCompletedEvent {
    pub task_id: String,
    pub kind: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TaskFailedEvent {
    pub task_id: String,
    pub kind: String,
    pub code: String,
    pub message: String,
}

/// 把任务生命周期映射为 Tauri 事件。事件名、payload 与触发时机与旧实现保持一致。
pub struct TauriTaskSink {
    app: AppHandle,
    kind: &'static str,
}

impl TauriTaskSink {
    pub fn new(app: AppHandle, kind: &'static str) -> Self {
        Self { app, kind }
    }
}

impl TaskSink for TauriTaskSink {
    fn progress(&self, task_id: &str, progress: ImportProgress) {
        let _ = self.app.emit(
            TASK_PROGRESS,
            TaskProgressEvent {
                task_id: task_id.to_string(),
                kind: self.kind.to_string(),
                processed: progress.processed,
                total: progress.total,
                message: progress.message,
            },
        );
    }

    fn complete(&self, task_id: &str) {
        let _ = self.app.emit(
            TASK_COMPLETED,
            TaskCompletedEvent {
                task_id: task_id.to_string(),
                kind: self.kind.to_string(),
            },
        );
    }

    fn fail(&self, task_id: &str, error: &AppError) {
        let _ = self.app.emit(
            TASK_FAILED,
            TaskFailedEvent {
                task_id: task_id.to_string(),
                kind: self.kind.to_string(),
                code: error.code().to_string(),
                message: error.to_string(),
            },
        );
    }
}
