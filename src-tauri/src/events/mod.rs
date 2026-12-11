#![allow(dead_code)]

pub mod task;

use serde::Serialize;
use tauri::{AppHandle, Emitter};

pub const TASK_PROGRESS: &str = "task://progress";
pub const TASK_COMPLETED: &str = "task://completed";
pub const TASK_FAILED: &str = "task://failed";
pub const WRITER_IMPORT_PROGRESS: &str = "writer-import://progress";

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportProgressEvent {
    pub processed: usize,
    pub total: usize,
}

pub fn emit_writer_import_progress(app: &AppHandle, processed: usize, total: usize) {
    let _ = app.emit(
        WRITER_IMPORT_PROGRESS,
        WriterImportProgressEvent { processed, total },
    );
}
