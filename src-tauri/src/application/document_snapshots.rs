use std::fs;
use std::path::Path;

use chrono::Utc;
use serde::Serialize;
use serde_json::{json, Value};
use sqlx::SqlitePool;

use crate::error::AppError;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;

const MAX_RETENTION: u32 = 100;

pub struct DocumentSnapshotInput {
    pub document_id: String,
    pub force: bool,
    pub min_interval_seconds: u64,
    pub retention: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DocumentSnapshotResult {
    pub skipped: bool,
    pub directory: Option<String>,
    pub txt_path: Option<String>,
    pub json_path: Option<String>,
}

pub struct DocumentSnapshotService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> DocumentSnapshotService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    pub async fn snapshot(
        &self,
        input: DocumentSnapshotInput,
    ) -> Result<DocumentSnapshotResult, AppError> {
        let document = DocumentRepository::new(self.pool)
            .get(&input.document_id)
            .await?
            .ok_or_else(|| AppError::business("DOCUMENT_NOT_FOUND", "文档不存在或已删除"))?;

        let work_segment = document
            .work_id
            .as_deref()
            .map(safe_segment)
            .unwrap_or_else(|| "unassigned".to_string());
        let document_segment = safe_segment(&document.id);
        let directory = self
            .storage
            .backups_dir
            .join("chapters")
            .join(work_segment)
            .join(document_segment);

        fs::create_dir_all(&directory)?;

        if !input.force
            && latest_snapshot_age(&directory)?.is_some_and(|age| age < input.min_interval_seconds)
        {
            return Ok(DocumentSnapshotResult {
                skipped: true,
                directory: Some(directory.to_string_lossy().into_owned()),
                txt_path: None,
                json_path: None,
            });
        }

        let now = Utc::now();
        let stem = format!("{}-r{}", now.format("%Y%m%d-%H%M%S-%3f"), document.revision);
        let txt_path = directory.join(format!("{stem}.txt"));
        let json_path = directory.join(format!("{stem}.json"));
        let content_json: Value =
            serde_json::from_str(&document.content_json).unwrap_or(Value::Null);

        let payload = json!({
            "documentId": document.id,
            "workId": document.work_id,
            "title": document.title,
            "revision": document.revision,
            "contentJson": content_json,
            "contentText": document.content_text,
            "updatedAt": document.updated_at,
            "snapshotAt": now.to_rfc3339(),
        });

        fs::write(&txt_path, document.content_text.as_bytes())?;

        if let Err(error) = fs::write(
            &json_path,
            serde_json::to_vec_pretty(&payload).map_err(AppError::from)?,
        ) {
            let _ = fs::remove_file(&txt_path);
            return Err(error.into());
        }

        prune_snapshots(&directory, input.retention.clamp(1, MAX_RETENTION))?;

        Ok(DocumentSnapshotResult {
            skipped: false,
            directory: Some(directory.to_string_lossy().into_owned()),
            txt_path: Some(txt_path.to_string_lossy().into_owned()),
            json_path: Some(json_path.to_string_lossy().into_owned()),
        })
    }
}

fn latest_snapshot_age(directory: &Path) -> Result<Option<u64>, AppError> {
    let mut latest: Option<u64> = None;

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();

        if !entry.file_type()?.is_file() || !name.ends_with(".json") {
            continue;
        }

        let modified = entry.metadata()?.modified()?;
        let age = modified
            .elapsed()
            .map(|duration| duration.as_secs())
            .unwrap_or(0);

        latest = Some(latest.map_or(age, |current| current.min(age)));
    }

    Ok(latest)
}

fn prune_snapshots(directory: &Path, retention: u32) -> Result<(), AppError> {
    let mut stems = Vec::new();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let path = entry.path();

        if !entry.file_type()?.is_file() {
            continue;
        }

        if path.extension().and_then(|value| value.to_str()) != Some("json") {
            continue;
        }

        if let Some(stem) = path.file_stem().and_then(|value| value.to_str()) {
            stems.push(stem.to_string());
        }
    }

    stems.sort();

    let remove_count = stems.len().saturating_sub(retention as usize);

    for stem in stems.into_iter().take(remove_count) {
        let _ = fs::remove_file(directory.join(format!("{stem}.json")));
        let _ = fs::remove_file(directory.join(format!("{stem}.txt")));
    }

    Ok(())
}

fn safe_segment(value: &str) -> String {
    let mut output = String::new();

    for character in value.chars() {
        if character.is_control()
            || matches!(
                character,
                '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'
            )
        {
            output.push('_');
        } else {
            output.push(character);
        }
    }

    let output = output.trim_matches(&[' ', '.'][..]).to_string();
    let output: String = output.chars().take(80).collect();

    if output.is_empty() {
        "unknown".to_string()
    } else {
        output
    }
}

#[cfg(test)]
#[path = "document_snapshots_tests.rs"]
mod tests;
