use serde::{Deserialize, Serialize};

pub const WRITER_BACKGROUND_FILLS: [&str; 3] = ["cover", "contain", "tile"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WriterBackgroundSide {
    Light,
    Dark,
}

impl WriterBackgroundSide {
    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_lowercase().as_str() {
            "light" => Some(Self::Light),
            "dark" => Some(Self::Dark),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WriterBackgroundSlot {
    pub relative_path: Option<String>,
    pub opacity: f64,
    pub fill: String,
    pub blur: f64,
}

impl Default for WriterBackgroundSlot {
    fn default() -> Self {
        Self {
            relative_path: None,
            opacity: 0.25,
            fill: "cover".to_string(),
            blur: 0.0,
        }
    }
}

/// 一套码字台背景图设置。亮色与暗色各有一张图，显示参数独立。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WriterBackground {
    pub enabled: bool,
    pub light: WriterBackgroundSlot,
    pub dark: WriterBackgroundSlot,
}

impl WriterBackground {
    pub fn has_image(&self) -> bool {
        self.light.relative_path.is_some() || self.dark.relative_path.is_some()
    }

    pub fn slot(&self, side: WriterBackgroundSide) -> &WriterBackgroundSlot {
        match side {
            WriterBackgroundSide::Light => &self.light,
            WriterBackgroundSide::Dark => &self.dark,
        }
    }

    fn slot_mut(&mut self, side: WriterBackgroundSide) -> &mut WriterBackgroundSlot {
        match side {
            WriterBackgroundSide::Light => &mut self.light,
            WriterBackgroundSide::Dark => &mut self.dark,
        }
    }

    pub fn set_path(&mut self, side: WriterBackgroundSide, path: Option<String>) -> Option<String> {
        std::mem::replace(&mut self.slot_mut(side).relative_path, path)
    }

    pub fn slots(&self) -> [&WriterBackgroundSlot; 2] {
        [&self.light, &self.dark]
    }
}
