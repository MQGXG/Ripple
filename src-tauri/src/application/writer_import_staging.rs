//! 分批导入中已归一化、待提交的章节。

use crate::domain::document::DocumentAsset;

pub struct PreparedChapter {
    pub(super) id: String,
    pub(super) title: String,
    pub(super) content_json: String,
    pub(super) content_text: String,
    pub(super) word_count: i64,
    pub(super) volume_title: Option<String>,
    pub(super) assets: Vec<DocumentAsset>,
}
