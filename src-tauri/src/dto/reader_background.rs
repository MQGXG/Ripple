use serde::{Deserialize, Serialize};

use crate::application::reader_background::ReaderBackgroundState;
use crate::domain::reader_background::{ReaderBackground, ReaderBackgroundSlot};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderBackgroundSlotDto {
    pub relative_path: Option<String>,
    pub opacity: f64,
    pub fill: String,
    pub blur: f64,
}

impl From<ReaderBackgroundSlot> for ReaderBackgroundSlotDto {
    fn from(slot: ReaderBackgroundSlot) -> Self {
        Self {
            relative_path: slot.relative_path,
            opacity: slot.opacity,
            fill: slot.fill,
            blur: slot.blur,
        }
    }
}

impl From<ReaderBackgroundSlotDto> for ReaderBackgroundSlot {
    fn from(slot: ReaderBackgroundSlotDto) -> Self {
        Self {
            relative_path: slot.relative_path,
            opacity: slot.opacity,
            fill: slot.fill,
            blur: slot.blur,
        }
    }
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderBackgroundDto {
    pub enabled: bool,
    pub light: ReaderBackgroundSlotDto,
    pub dark: ReaderBackgroundSlotDto,
}

impl From<ReaderBackground> for ReaderBackgroundDto {
    fn from(settings: ReaderBackground) -> Self {
        Self {
            enabled: settings.enabled,
            light: settings.light.into(),
            dark: settings.dark.into(),
        }
    }
}

impl From<ReaderBackgroundDto> for ReaderBackground {
    fn from(settings: ReaderBackgroundDto) -> Self {
        Self {
            enabled: settings.enabled,
            light: settings.light.into(),
            dark: settings.dark.into(),
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderBackgroundStateDto {
    pub global: ReaderBackgroundDto,
    pub book: Option<ReaderBackgroundDto>,
}

impl From<ReaderBackgroundState> for ReaderBackgroundStateDto {
    fn from(state: ReaderBackgroundState) -> Self {
        Self {
            global: state.global.into(),
            book: state.book.map(ReaderBackgroundDto::from),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderBackgroundImageInputDto {
    pub book_id: Option<String>,
    pub side: String,
    pub path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReaderBackgroundSideInputDto {
    pub book_id: Option<String>,
    pub side: String,
}
