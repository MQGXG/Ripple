use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// 前端设置快照。只包含 `ui.` 前缀的键，避免泄露内部设置。
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SettingsValuesDto {
    pub values: BTreeMap<String, String>,
}

impl From<BTreeMap<String, String>> for SettingsValuesDto {
    fn from(values: BTreeMap<String, String>) -> Self {
        Self { values }
    }
}
