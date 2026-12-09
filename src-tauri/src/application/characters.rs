use std::collections::HashSet;

use chrono::Utc;
use serde_json::Value;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::tags::{normalize_tag_names, ENTITY_TYPE_CHARACTER};
use crate::domain::character::{
    Character, CharacterAlias, CharacterAttribute, CharacterStatus, CharacterSummary,
};
use crate::domain::document::{document_text, EMPTY_DOCUMENT_JSON};
use crate::error::AppError;
use crate::infrastructure::database::repositories::character_group_repository::CharacterGroupRepository;
use crate::infrastructure::database::repositories::character_repository::{
    CharacterRepository, CharacterUpdate,
};
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;

const MAX_NAME_CHARS: usize = 80;
const MAX_TAGLINE_CHARS: usize = 200;
const MAX_GROUP_NAME_CHARS: usize = 40;
const MAX_ALIASES: usize = 20;
const MAX_ALIAS_CHARS: usize = 40;
const MAX_ATTRIBUTES: usize = 30;
const MAX_ATTRIBUTE_KEY_CHARS: usize = 40;
const MAX_ATTRIBUTE_VALUE_CHARS: usize = 500;
const MAX_JSON_BYTES: usize = 10 * 1024 * 1024;
const MAX_TEXT_CHARS: usize = 200_000;
const MAX_ORDER_ITEMS: usize = 2_000;

pub struct CharacterAliasInput {
    pub name: String,
    pub recognize: bool,
}

pub struct CharacterAttributeInput {
    pub key: String,
    pub value: String,
}

pub struct CreateCharacterInput {
    pub work_id: String,
    pub group_id: Option<String>,
    pub name: String,
    pub tagline: String,
    pub aliases: Vec<CharacterAliasInput>,
    pub intro_json: Option<Value>,
    pub attributes: Vec<CharacterAttributeInput>,
    pub profile_document_id: Option<String>,
    pub color: String,
    pub tags: Vec<String>,
}

pub struct UpdateCharacterInput {
    pub id: String,
    pub base_revision: i64,
    pub group_id: Option<String>,
    pub name: String,
    pub tagline: String,
    pub aliases: Vec<CharacterAliasInput>,
    pub intro_json: Option<Value>,
    pub attributes: Vec<CharacterAttributeInput>,
    pub profile_document_id: Option<String>,
    pub color: String,
    pub tags: Vec<String>,
}

pub struct ReorderCharactersInput {
    pub work_id: String,
    pub group_id: Option<String>,
    pub ordered_ids: Vec<String>,
}

pub struct ReorderCharacterGroupsInput {
    pub work_id: String,
    pub ordered_ids: Vec<String>,
}

pub struct CharacterService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> CharacterService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_groups(
        &self,
        work_id: &str,
    ) -> Result<Vec<crate::domain::character::CharacterGroup>, AppError> {
        let work_id = normalize_id(work_id, "作品 ID")?;
        ensure_work_active(self.pool, &work_id).await?;

        CharacterGroupRepository::new(self.pool)
            .list(&work_id)
            .await
    }

    pub async fn create_group(
        &self,
        work_id: &str,
        name: &str,
    ) -> Result<crate::domain::character::CharacterGroup, AppError> {
        let work_id = normalize_id(work_id, "作品 ID")?;
        let name = normalize_group_name(name)?;
        ensure_work_active(self.pool, &work_id).await?;

        let repository = CharacterGroupRepository::new(self.pool);

        if repository.name_exists(&work_id, &name, None).await? {
            return Err(group_name_conflict());
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let group = crate::domain::character::CharacterGroup {
            id: Uuid::new_v4().to_string(),
            work_id: work_id.clone(),
            name,
            sort_order: CharacterGroupRepository::next_sort_order_in(&mut tx, &work_id).await?,
            created_at: now.clone(),
            updated_at: now,
        };

        CharacterGroupRepository::create_in(&mut tx, &group).await?;
        tx.commit().await?;

        Ok(group)
    }

    pub async fn rename_group(
        &self,
        id: &str,
        name: &str,
    ) -> Result<crate::domain::character::CharacterGroup, AppError> {
        let id = normalize_id(id, "分组 ID")?;
        let name = normalize_group_name(name)?;
        let repository = CharacterGroupRepository::new(self.pool);
        let existing = repository.get(&id).await?.ok_or_else(group_not_found)?;

        if repository
            .name_exists(&existing.work_id, &name, Some(&id))
            .await?
        {
            return Err(group_name_conflict());
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !CharacterGroupRepository::rename_in(&mut tx, &id, &name, &now).await? {
            tx.rollback().await?;
            return Err(group_not_found());
        }

        tx.commit().await?;
        repository.get(&id).await?.ok_or_else(group_not_found)
    }

    /// 解散分组：角色回到未分组，不删除角色。
    pub async fn delete_group(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id, "分组 ID")?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        CharacterGroupRepository::ungroup_characters_in(&mut tx, &id, &now).await?;

        if !CharacterGroupRepository::delete_in(&mut tx, &id).await? {
            tx.rollback().await?;
            return Err(group_not_found());
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn reorder_groups(&self, input: ReorderCharacterGroupsInput) -> Result<(), AppError> {
        let work_id = normalize_id(&input.work_id, "作品 ID")?;

        if input.ordered_ids.is_empty() {
            return Err(invalid("分组顺序不能为空"));
        }

        let ordered_ids = normalize_ordered_ids(input.ordered_ids)?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let current = CharacterGroupRepository::list_ids_in(&work_id, &mut tx).await?;

        if !same_id_set(&current, &ordered_ids) {
            tx.rollback().await?;
            return Err(invalid("分组顺序与当前分组不一致，请刷新后重试"));
        }

        for (index, id) in ordered_ids.iter().enumerate() {
            CharacterGroupRepository::set_sort_order_in(&mut tx, id, index as i64, &now).await?;
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn list(
        &self,
        work_id: &str,
        status: Option<String>,
    ) -> Result<Vec<CharacterSummary>, AppError> {
        let work_id = normalize_id(work_id, "作品 ID")?;
        let status = parse_status(status.as_deref())?;
        ensure_work_active(self.pool, &work_id).await?;

        CharacterRepository::new(self.pool)
            .list(&work_id, status)
            .await
    }

    pub async fn get(&self, id: &str) -> Result<Character, AppError> {
        let id = normalize_id(id, "角色 ID")?;
        CharacterRepository::new(self.pool)
            .get(&id)
            .await?
            .ok_or_else(character_not_found)
    }

    pub async fn create(&self, input: CreateCharacterInput) -> Result<Character, AppError> {
        let work_id = normalize_id(&input.work_id, "作品 ID")?;
        let name = normalize_character_name(&input.name)?;
        let tagline = normalize_tagline(&input.tagline)?;
        let (aliases_json, aliases_text) = normalize_aliases(input.aliases)?;
        let (intro_json, intro_text) = normalize_intro(input.intro_json)?;
        let attributes_json = normalize_attributes(input.attributes)?;
        let color = normalize_color(&input.color)?;
        let tags = normalize_tags(input.tags)?;
        ensure_work_active(self.pool, &work_id).await?;

        let group_id = normalize_optional_id(input.group_id, "分组 ID")?;
        ensure_group_in_work(self.pool, group_id.as_deref(), &work_id).await?;
        let profile_document_id = normalize_optional_id(input.profile_document_id, "设定文档 ID")?;
        ensure_document_in_work(self.pool, profile_document_id.as_deref(), &work_id).await?;

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let sort_order =
            CharacterRepository::next_sort_order_in(&mut tx, &work_id, group_id.as_deref()).await?;
        let character = Character {
            id: Uuid::new_v4().to_string(),
            work_id: work_id.clone(),
            group_id: group_id.clone(),
            name,
            tagline,
            aliases_json,
            aliases_text,
            intro_json,
            intro_text,
            attributes_json,
            profile_document_id,
            color,
            sort_order,
            revision: 0,
            created_at: now.clone(),
            updated_at: now.clone(),
            deleted_at: None,
            tags: Vec::new(),
        };

        CharacterRepository::create_in(&mut tx, &character).await?;
        TagRepository::replace_entity_tags_in(
            &mut tx,
            ENTITY_TYPE_CHARACTER,
            &character.id,
            &tags,
            &now,
        )
        .await?;
        tx.commit().await?;

        CharacterRepository::new(self.pool)
            .get(&character.id)
            .await?
            .ok_or_else(character_not_found)
    }

    pub async fn update(&self, input: UpdateCharacterInput) -> Result<Character, AppError> {
        let id = normalize_id(&input.id, "角色 ID")?;

        if input.base_revision < 0 {
            return Err(invalid("baseRevision 非法"));
        }

        let name = normalize_character_name(&input.name)?;
        let tagline = normalize_tagline(&input.tagline)?;
        let (aliases_json, aliases_text) = normalize_aliases(input.aliases)?;
        let (intro_json, intro_text) = normalize_intro(input.intro_json)?;
        let attributes_json = normalize_attributes(input.attributes)?;
        let color = normalize_color(&input.color)?;
        let tags = normalize_tags(input.tags)?;
        let repository = CharacterRepository::new(self.pool);
        let existing = repository.get(&id).await?.ok_or_else(character_not_found)?;

        if existing.revision != input.base_revision {
            return Err(revision_conflict(existing.revision));
        }

        let group_id = normalize_optional_id(input.group_id, "分组 ID")?;
        ensure_group_in_work(self.pool, group_id.as_deref(), &existing.work_id).await?;
        let profile_document_id = normalize_optional_id(input.profile_document_id, "设定文档 ID")?;
        ensure_document_in_work(self.pool, profile_document_id.as_deref(), &existing.work_id)
            .await?;

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let sort_order = if existing.group_id == group_id {
            existing.sort_order
        } else {
            CharacterRepository::next_sort_order_in(&mut tx, &existing.work_id, group_id.as_deref())
                .await?
        };

        let updated = CharacterRepository::update_in(
            &mut tx,
            &CharacterUpdate {
                id: &id,
                base_revision: input.base_revision,
                name: &name,
                tagline: &tagline,
                aliases_json: &aliases_json,
                aliases_text: &aliases_text,
                intro_json: &intro_json,
                intro_text: &intro_text,
                attributes_json: &attributes_json,
                profile_document_id: profile_document_id.as_deref(),
                color: &color,
                group_id: group_id.as_deref(),
                sort_order,
                updated_at: &now,
            },
        )
        .await?;

        if !updated {
            tx.rollback().await?;
            return Err(update_conflict(self.pool, &id).await);
        }

        TagRepository::replace_entity_tags_in(&mut tx, ENTITY_TYPE_CHARACTER, &id, &tags, &now)
            .await?;
        tx.commit().await?;

        repository.get(&id).await?.ok_or_else(character_not_found)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id, "角色 ID")?;
        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        if !CharacterRepository::soft_delete_in(&mut tx, &id, &now).await? {
            tx.rollback().await?;
            return Err(character_not_found());
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn restore(&self, id: &str) -> Result<Character, AppError> {
        let id = normalize_id(id, "角色 ID")?;
        let repository = CharacterRepository::new(self.pool);
        let existing = repository
            .get_any(&id)
            .await?
            .ok_or_else(character_not_found)?;

        if existing.deleted_at.is_none() {
            return Err(invalid("角色未在回收站中"));
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let sort_order = CharacterRepository::next_sort_order_in(
            &mut tx,
            &existing.work_id,
            existing.group_id.as_deref(),
        )
        .await?;

        if !CharacterRepository::restore_in(&mut tx, &id, sort_order, &now).await? {
            tx.rollback().await?;
            return Err(character_not_found());
        }

        tx.commit().await?;
        repository.get(&id).await?.ok_or_else(character_not_found)
    }

    pub async fn purge(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id, "角色 ID")?;
        let character = CharacterRepository::new(self.pool)
            .get_any(&id)
            .await?
            .ok_or_else(character_not_found)?;

        if character.deleted_at.is_none() {
            return Err(invalid("请先将角色移入回收站"));
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        TagRepository::replace_entity_tags_in(&mut tx, ENTITY_TYPE_CHARACTER, &id, &[], &now)
            .await?;

        if !CharacterRepository::hard_delete_in(&mut tx, &id).await? {
            tx.rollback().await?;
            return Err(character_not_found());
        }

        tx.commit().await?;
        Ok(())
    }

    pub async fn reorder(&self, input: ReorderCharactersInput) -> Result<(), AppError> {
        let work_id = normalize_id(&input.work_id, "作品 ID")?;

        if input.ordered_ids.is_empty() {
            return Err(invalid("角色顺序不能为空"));
        }

        let group_id = normalize_optional_id(input.group_id, "分组 ID")?;
        ensure_group_in_work(self.pool, group_id.as_deref(), &work_id).await?;
        let ordered_ids = normalize_ordered_ids(input.ordered_ids)?;
        let repository = CharacterRepository::new(self.pool);
        let current = repository
            .list_active_ids_in_group(&work_id, group_id.as_deref())
            .await?;

        if !same_id_set(&current, &ordered_ids) {
            return Err(invalid("角色顺序与当前分组不一致，请刷新后重试"));
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;

        for (index, id) in ordered_ids.iter().enumerate() {
            CharacterRepository::set_sort_order_in(&mut tx, id, index as i64, &now).await?;
        }

        tx.commit().await?;
        Ok(())
    }
}

pub(crate) async fn ensure_work_active(pool: &SqlitePool, work_id: &str) -> Result<(), AppError> {
    if WriterWorkRepository::new(pool)
        .get_active(work_id)
        .await?
        .is_none()
    {
        return Err(AppError::business(
            "WRITER_WORK_NOT_FOUND",
            "作品不存在或已删除",
        ));
    }

    Ok(())
}

async fn ensure_document_in_work(
    pool: &SqlitePool,
    document_id: Option<&str>,
    work_id: &str,
) -> Result<(), AppError> {
    let Some(document_id) = document_id else {
        return Ok(());
    };

    let document = DocumentRepository::new(pool)
        .get(document_id)
        .await?
        .ok_or_else(|| invalid("设定文档不存在或已删除"))?;

    if document.work_id.as_deref() != Some(work_id) {
        return Err(invalid("设定文档不属于当前作品"));
    }

    Ok(())
}

async fn ensure_group_in_work(
    pool: &SqlitePool,
    group_id: Option<&str>,
    work_id: &str,
) -> Result<(), AppError> {
    let Some(group_id) = group_id else {
        return Ok(());
    };

    let group = CharacterGroupRepository::new(pool)
        .get(group_id)
        .await?
        .ok_or_else(group_not_found)?;

    if group.work_id != work_id {
        return Err(invalid("分组不属于当前作品"));
    }

    Ok(())
}

pub(crate) fn normalize_character_name(name: &str) -> Result<String, AppError> {
    normalize_required_text(name, MAX_NAME_CHARS, "角色名称")
}

fn normalize_group_name(name: &str) -> Result<String, AppError> {
    normalize_required_text(name, MAX_GROUP_NAME_CHARS, "分组名称")
}

fn normalize_required_text(value: &str, max_chars: usize, field: &str) -> Result<String, AppError> {
    let value = value.trim();

    if value.is_empty() {
        return Err(invalid(format!("{field}不能为空")));
    }

    if value.chars().count() > max_chars {
        return Err(invalid(format!("{field}不能超过 {max_chars} 个字符")));
    }

    if value.chars().any(char::is_control) {
        return Err(invalid(format!("{field}包含控制字符")));
    }

    Ok(value.to_string())
}

fn normalize_aliases(aliases: Vec<CharacterAliasInput>) -> Result<(String, String), AppError> {
    let mut result: Vec<CharacterAlias> = Vec::new();

    for raw in aliases {
        let alias = raw.name.trim();

        if alias.is_empty() {
            continue;
        }

        if alias.chars().count() > MAX_ALIAS_CHARS {
            return Err(invalid(format!("别名不能超过 {MAX_ALIAS_CHARS} 个字符")));
        }

        if alias.chars().any(char::is_control) {
            return Err(invalid("别名包含控制字符"));
        }

        if result
            .iter()
            .any(|existing| existing.name.to_lowercase() == alias.to_lowercase())
        {
            continue;
        }

        result.push(CharacterAlias {
            name: alias.to_string(),
            recognize: raw.recognize,
        });
    }

    if result.len() > MAX_ALIASES {
        return Err(invalid(format!("最多 {MAX_ALIASES} 个别名")));
    }

    let aliases_text = result
        .iter()
        .map(|alias| alias.name.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let aliases_json = serde_json::to_string(&result).map_err(|_| invalid("别名序列化失败"))?;

    Ok((aliases_json, aliases_text))
}

fn normalize_tagline(tagline: &str) -> Result<String, AppError> {
    let tagline = tagline.trim();

    if tagline.chars().count() > MAX_TAGLINE_CHARS {
        return Err(invalid(format!(
            "一句话简介不能超过 {MAX_TAGLINE_CHARS} 个字符"
        )));
    }

    if tagline.chars().any(|ch| ch.is_control() && ch != '\n') {
        return Err(invalid("一句话简介包含控制字符"));
    }

    Ok(tagline.to_string())
}

fn normalize_attributes(attributes: Vec<CharacterAttributeInput>) -> Result<String, AppError> {
    let mut result: Vec<CharacterAttribute> = Vec::new();

    for raw in attributes {
        let key = raw.key.trim();
        let value = raw.value.trim();

        if key.is_empty() && value.is_empty() {
            continue;
        }

        if key.is_empty() {
            return Err(invalid("属性名不能为空"));
        }

        if key.chars().count() > MAX_ATTRIBUTE_KEY_CHARS {
            return Err(invalid(format!(
                "属性名不能超过 {MAX_ATTRIBUTE_KEY_CHARS} 个字符"
            )));
        }

        if key.chars().any(char::is_control) {
            return Err(invalid("属性名包含控制字符"));
        }

        if value.chars().count() > MAX_ATTRIBUTE_VALUE_CHARS {
            return Err(invalid(format!(
                "属性值不能超过 {MAX_ATTRIBUTE_VALUE_CHARS} 个字符"
            )));
        }

        if value.chars().any(|ch| ch.is_control() && ch != '\n') {
            return Err(invalid("属性值包含控制字符"));
        }

        if result
            .iter()
            .any(|existing| existing.key.to_lowercase() == key.to_lowercase())
        {
            return Err(invalid("属性名不能重复"));
        }

        result.push(CharacterAttribute {
            key: key.to_string(),
            value: value.to_string(),
        });
    }

    if result.len() > MAX_ATTRIBUTES {
        return Err(invalid(format!("最多 {MAX_ATTRIBUTES} 个自定义属性")));
    }

    serde_json::to_string(&result).map_err(|_| invalid("自定义属性序列化失败"))
}

fn normalize_color(color: &str) -> Result<String, AppError> {
    let color = color.trim();

    if color.is_empty() {
        return Ok(String::new());
    }

    let valid = color.len() == 7
        && color.starts_with('#')
        && color.chars().skip(1).all(|ch| ch.is_ascii_hexdigit());

    if !valid {
        return Err(invalid("角色颜色必须是 #RRGGBB 格式"));
    }

    Ok(color.to_ascii_lowercase())
}

fn normalize_intro(value: Option<Value>) -> Result<(String, String), AppError> {
    let value = match value {
        Some(value) => value,
        None => {
            serde_json::from_str(EMPTY_DOCUMENT_JSON).map_err(|_| invalid("默认角色简介非法"))?
        }
    };

    let object = value
        .as_object()
        .ok_or_else(|| invalid("角色简介必须是 JSON 对象"))?;

    if object.get("type").and_then(Value::as_str) != Some("doc") {
        return Err(invalid("角色简介根节点必须是 doc"));
    }

    if let Some(content) = object.get("content") {
        if !content.is_array() {
            return Err(invalid("角色简介 content 必须是数组"));
        }
    }

    let intro_json = serde_json::to_string(&value).map_err(|_| invalid("角色简介不是合法 JSON"))?;

    if intro_json.len() > MAX_JSON_BYTES {
        return Err(invalid(format!(
            "角色简介超过 {} MB",
            MAX_JSON_BYTES / 1024 / 1024
        )));
    }

    let intro_text = document_text(&value);

    if intro_text.chars().count() > MAX_TEXT_CHARS {
        return Err(invalid(format!("角色简介文本超过 {MAX_TEXT_CHARS} 个字符")));
    }

    Ok((intro_json, intro_text))
}

fn normalize_tags(tags: Vec<String>) -> Result<Vec<String>, AppError> {
    normalize_tag_names(tags).map_err(invalid)
}

pub(crate) fn normalize_id(id: &str, field: &str) -> Result<String, AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > 64 {
        return Err(invalid(format!("{field}非法")));
    }

    Ok(id.to_string())
}

fn normalize_optional_id(id: Option<String>, field: &str) -> Result<Option<String>, AppError> {
    let Some(id) = id else {
        return Ok(None);
    };

    let id = id.trim();

    if id.is_empty() {
        return Ok(None);
    }

    if id.chars().count() > 64 {
        return Err(invalid(format!("{field}非法")));
    }

    Ok(Some(id.to_string()))
}

fn normalize_ordered_ids(ids: Vec<String>) -> Result<Vec<String>, AppError> {
    if ids.len() > MAX_ORDER_ITEMS {
        return Err(invalid(format!("单次最多排序 {MAX_ORDER_ITEMS} 项")));
    }

    let mut seen = HashSet::new();
    let mut ordered = Vec::with_capacity(ids.len());

    for id in ids {
        let id = normalize_id(&id, "排序项 ID")?;

        if !seen.insert(id.clone()) {
            return Err(invalid("排序顺序包含重复项"));
        }

        ordered.push(id);
    }

    Ok(ordered)
}

fn same_id_set(current: &[String], ordered: &[String]) -> bool {
    if current.len() != ordered.len() {
        return false;
    }

    let current: HashSet<&str> = current.iter().map(String::as_str).collect();
    ordered.iter().all(|id| current.contains(id.as_str()))
}

fn parse_status(status: Option<&str>) -> Result<CharacterStatus, AppError> {
    match status.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("active") => Ok(CharacterStatus::Active),
        Some("deleted") => Ok(CharacterStatus::Deleted),
        Some(_) => Err(invalid("角色状态非法")),
    }
}

async fn update_conflict(pool: &SqlitePool, id: &str) -> AppError {
    match CharacterRepository::new(pool).get_any(id).await {
        Ok(Some(character)) if character.deleted_at.is_none() => {
            revision_conflict(character.revision)
        }
        _ => character_not_found(),
    }
}

fn character_not_found() -> AppError {
    AppError::business("CHARACTER_NOT_FOUND", "角色不存在或已删除")
}

fn group_not_found() -> AppError {
    AppError::business("CHARACTER_GROUP_NOT_FOUND", "角色分组不存在")
}

fn group_name_conflict() -> AppError {
    AppError::business("CHARACTER_GROUP_NAME_CONFLICT", "已存在同名角色分组")
}

fn revision_conflict(current_revision: i64) -> AppError {
    AppError::business_with_details(
        "CHARACTER_REVISION_CONFLICT",
        "角色已被其他窗口修改，请重新加载",
        serde_json::json!({ "currentRevision": current_revision }),
    )
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("CHARACTER_INVALID_INPUT", message)
}

#[cfg(test)]
#[path = "characters_tests.rs"]
mod tests;
