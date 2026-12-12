use serde::{Deserialize, Serialize};

use crate::application::appearance::AppearanceBackground;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppearanceBackgroundDto {
    pub relative_path: Option<String>,
}

impl From<AppearanceBackground> for AppearanceBackgroundDto {
    fn from(background: AppearanceBackground) -> Self {
        Self {
            relative_path: background.relative_path,
        }
    }
}
