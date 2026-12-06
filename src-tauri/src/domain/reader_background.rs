use serde::{Deserialize, Serialize};

pub const READER_BACKGROUND_FILLS: [&str; 3] = ["cover", "contain", "tile"];

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReaderBackgroundSlot {
    pub relative_path: Option<String>,
    pub opacity: f64,
    pub fill: String,
    pub blur: f64,
}

impl Default for ReaderBackgroundSlot {
    fn default() -> Self {
        Self {
            relative_path: None,
            opacity: 0.25,
            fill: "cover".to_string(),
            blur: 0.0,
        }
    }
}

/// 一套阅读器背景图设置。亮色与暗色各有一张图，显示参数独立。
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReaderBackground {
    pub enabled: bool,
    pub light: ReaderBackgroundSlot,
    pub dark: ReaderBackgroundSlot,
}

impl ReaderBackground {
    pub fn has_image(&self) -> bool {
        self.light.relative_path.is_some() || self.dark.relative_path.is_some()
    }

    pub fn slots(&self) -> [&ReaderBackgroundSlot; 2] {
        [&self.light, &self.dark]
    }
}
