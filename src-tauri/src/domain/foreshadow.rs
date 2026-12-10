/// 伏笔状态：待埋下 → 待回收 → 已回收。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForeshadowStatus {
    Unplanted,
    Planted,
    Recovered,
}

impl ForeshadowStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Unplanted => "unplanted",
            Self::Planted => "planted",
            Self::Recovered => "recovered",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "unplanted" => Some(Self::Unplanted),
            "planted" => Some(Self::Planted),
            "recovered" => Some(Self::Recovered),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct Foreshadow {
    pub id: String,
    pub work_id: String,
    pub title: String,
    pub description: String,
    pub status: ForeshadowStatus,
    /// 埋下位置的 JSON 锚点；未记录时为 None。
    pub planted_locator_json: Option<String>,
    /// 回收位置的 JSON 锚点；未记录时为 None。
    pub recovered_locator_json: Option<String>,
    pub sort_order: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
}
