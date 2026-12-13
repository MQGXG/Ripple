use serde::{Deserialize, Serialize};

use crate::domain::writer_background::{WriterBackground, WriterBackgroundSlot};

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterBackgroundSlotDto {
    pub relative_path: Option<String>,
    pub opacity: f64,
    pub fill: String,
    pub blur: f64,
}

impl From<WriterBackgroundSlot> for WriterBackgroundSlotDto {
    fn from(slot: WriterBackgroundSlot) -> Self {
        Self {
            relative_path: slot.relative_path,
            opacity: slot.opacity,
            fill: slot.fill,
            blur: slot.blur,
        }
    }
}

impl From<WriterBackgroundSlotDto> for WriterBackgroundSlot {
    fn from(slot: WriterBackgroundSlotDto) -> Self {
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
pub struct WriterBackgroundDto {
    pub enabled: bool,
    pub light: WriterBackgroundSlotDto,
    pub dark: WriterBackgroundSlotDto,
}

impl From<WriterBackground> for WriterBackgroundDto {
    fn from(settings: WriterBackground) -> Self {
        Self {
            enabled: settings.enabled,
            light: settings.light.into(),
            dark: settings.dark.into(),
        }
    }
}

impl From<WriterBackgroundDto> for WriterBackground {
    fn from(settings: WriterBackgroundDto) -> Self {
        Self {
            enabled: settings.enabled,
            light: settings.light.into(),
            dark: settings.dark.into(),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterBackgroundImageInputDto {
    pub side: String,
    pub path: String,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterBackgroundSideInputDto {
    pub side: String,
}
