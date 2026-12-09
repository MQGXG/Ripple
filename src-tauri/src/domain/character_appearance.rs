/// 章节扫描源：只包含出场统计需要的最小字段。
#[derive(Debug, Clone)]
pub struct DocumentScanSource {
    pub id: String,
    pub content_text: String,
}

/// 扫描时读取的角色匹配信息。
#[derive(Debug, Clone)]
pub struct CharacterScanTarget {
    pub id: String,
    pub name: String,
    pub aliases_json: String,
}

/// 待写入的出场记录。
#[derive(Debug, Clone)]
pub struct NewCharacterAppearance {
    pub character_id: String,
    pub document_id: String,
    pub work_id: String,
    pub occurrence_count: i64,
    pub first_offset: Option<i64>,
}

/// 角色在整部作品中的出场概览。
#[derive(Debug, Clone)]
pub struct CharacterAppearanceOverview {
    pub character_id: String,
    pub document_count: i64,
    pub total_count: i64,
}

/// 角色在单个章节中的出场记录。
#[derive(Debug, Clone)]
pub struct CharacterAppearance {
    pub document_id: String,
    pub document_title: String,
    pub occurrence_count: i64,
    pub first_offset: Option<i64>,
}
