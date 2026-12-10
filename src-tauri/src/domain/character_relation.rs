/// 角色关系（无向）。`from` / `to` 按角色 ID 规范排序后存储，保证同一对角色只有一条关系。
/// 称谓带方向：`from_label` 是 from 对 to 的称呼，`to_label` 是 to 对 from 的称呼。
#[derive(Debug, Clone)]
pub struct CharacterRelation {
    pub id: String,
    pub work_id: String,
    pub from_character_id: String,
    pub to_character_id: String,
    pub from_name: String,
    pub to_name: String,
    pub from_label: String,
    pub to_label: String,
    pub description: String,
    pub sort_order: i64,
    pub created_at: String,
    pub updated_at: String,
}
