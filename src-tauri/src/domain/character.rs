use crate::domain::tag::Tag;

/// 角色别名：`recognize` 控制是否参与正文高亮与出场扫描。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CharacterAlias {
    pub name: String,
    pub recognize: bool,
}

/// 角色自定义属性，按顺序保存，键在同一角色内唯一。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CharacterAttribute {
    pub key: String,
    pub value: String,
}

#[derive(Debug, Clone)]
pub struct Character {
    pub id: String,
    pub work_id: String,
    pub group_id: Option<String>,
    pub name: String,
    pub tagline: String,
    pub aliases_json: String,
    pub aliases_text: String,
    pub intro_json: String,
    pub intro_text: String,
    pub attributes_json: String,
    pub profile_document_id: Option<String>,
    pub color: String,
    pub sort_order: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub tags: Vec<Tag>,
}

/// 左栏列表使用的轻量记录：不返回完整简介 JSON 与自定义属性。
#[derive(Debug, Clone)]
pub struct CharacterSummary {
    pub id: String,
    pub work_id: String,
    pub group_id: Option<String>,
    pub name: String,
    pub tagline: String,
    pub aliases_json: String,
    pub intro_preview: String,
    pub profile_document_id: Option<String>,
    pub color: String,
    pub sort_order: i64,
    pub revision: i64,
    pub created_at: String,
    pub updated_at: String,
    pub deleted_at: Option<String>,
    pub tags: Vec<Tag>,
}

#[derive(Debug, Clone)]
pub struct CharacterGroup {
    pub id: String,
    pub work_id: String,
    pub name: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CharacterStatus {
    Active,
    Deleted,
}

/// 解析持久化别名。兼容早期字符串数组，统一返回带识别开关的结构。
pub fn parse_aliases_json(raw: &str) -> serde_json::Result<Vec<CharacterAlias>> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum StoredAlias {
        Plain(String),
        Detailed {
            name: String,
            #[serde(default = "default_recognize")]
            recognize: bool,
        },
    }

    fn default_recognize() -> bool {
        true
    }

    let stored: Vec<StoredAlias> = serde_json::from_str(raw)?;

    Ok(stored
        .into_iter()
        .map(|alias| match alias {
            StoredAlias::Plain(name) => CharacterAlias {
                name,
                recognize: true,
            },
            StoredAlias::Detailed { name, recognize } => CharacterAlias { name, recognize },
        })
        .collect())
}

pub fn parse_attributes_json(raw: &str) -> serde_json::Result<Vec<CharacterAttribute>> {
    serde_json::from_str(raw)
}
