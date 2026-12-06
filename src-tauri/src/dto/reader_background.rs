use serde::{Deserialize, Serialize};

use crate::application::reader_background::ReaderBackgroundUpdate;
use crate::domain::reader_background::ReaderBackground;

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderBackgroundDto {
    pub enabled: bool,
    pub relative_path: Option<String>,
    pub opacity: f64,
    pub fill: String,
    pub blur: f64,
}

impl From<ReaderBackground> for ReaderBackgroundDto {
    fn from(settings: ReaderBackground) -> Self {
        Self {
            enabled: settings.enabled,
            relative_path: settings.relative_path,
            opacity: settings.opacity,
            fill: settings.fill,
            blur: settings.blur,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderBackgroundUpdateDto {
    pub enabled: bool,
    pub opacity: f64,
    pub fill: String,
    pub blur: f64,
}

impl From<ReaderBackgroundUpdateDto> for ReaderBackgroundUpdate {
    fn from(input: ReaderBackgroundUpdateDto) -> Self {
        Self {
            enabled: input.enabled,
            opacity: input.opacity,
            fill: input.fill,
            blur: input.blur,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderBackgroundImageInputDto {
    pub path: String,
}
