use serde::{Deserialize, Serialize};

pub const READER_BACKGROUND_FILLS: [&str; 3] = ["cover", "contain", "tile"];

/// 阅读器背景图设置。图片文件托管在 `library/backgrounds/`，
/// 这里只保存相对路径与显示参数。
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct ReaderBackground {
    pub enabled: bool,
    pub relative_path: Option<String>,
    pub opacity: f64,
    pub fill: String,
    pub blur: f64,
}

impl Default for ReaderBackground {
    fn default() -> Self {
        Self {
            enabled: false,
            relative_path: None,
            opacity: 0.25,
            fill: "cover".to_string(),
            blur: 0.0,
        }
    }
}
