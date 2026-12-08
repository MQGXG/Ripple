use serde::{Deserialize, Serialize};

use crate::application::backup::{BackupInspection, BackupSummary, RestorePreparation};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupPathInputDto {
    pub path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateBackupInputDto {
    pub path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAutoBackupInputDto {
    pub directory: String,
    pub retention: u32,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummaryDto {
    pub path: String,
    pub bytes: u64,
    pub files: usize,
    pub created_at: String,
}

impl From<BackupSummary> for BackupSummaryDto {
    fn from(summary: BackupSummary) -> Self {
        Self {
            path: summary.path,
            bytes: summary.bytes,
            files: summary.files,
            created_at: summary.created_at,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInspectionDto {
    pub app_version: String,
    pub schema_version: String,
    pub created_at: String,
    pub files: usize,
    pub bytes: u64,
    pub format_version: u32,
}

impl From<BackupInspection> for BackupInspectionDto {
    fn from(inspection: BackupInspection) -> Self {
        Self {
            app_version: inspection.app_version,
            schema_version: inspection.schema_version,
            created_at: inspection.created_at,
            files: inspection.files,
            bytes: inspection.bytes,
            format_version: inspection.format_version,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorePreparationDto {
    pub requires_restart: bool,
    pub files: usize,
    pub bytes: u64,
    pub created_at: String,
}

impl From<RestorePreparation> for RestorePreparationDto {
    fn from(preparation: RestorePreparation) -> Self {
        Self {
            requires_restart: preparation.requires_restart,
            files: preparation.files,
            bytes: preparation.bytes,
            created_at: preparation.created_at,
        }
    }
}
