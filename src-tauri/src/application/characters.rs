use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::character_inputs::{
    character_not_found, group_name_conflict, group_not_found, invalid, normalize_aliases,
    normalize_attributes, normalize_character_name, normalize_color, normalize_group_name,
    normalize_intro, normalize_optional_id, normalize_ordered_ids, normalize_tagline,
    normalize_tags, parse_status, revision_conflict, same_id_set,
};
use crate::application::tags::ENTITY_TYPE_CHARACTER;
use crate::domain::character::{Character, CharacterSummary};
use crate::error::AppError;
use crate::infrastructure::database::repositories::character_group_repository::CharacterGroupRepository;
use crate::infrastructure::database::repositories::character_repository::{
    CharacterRepository, CharacterUpdate,
};
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::database::repositories::tag_repository::TagRepository;
use crate::infrastructure::database::repositories::writer_work_repository::WriterWorkRepository;

pub(crate) use crate::application::character_inputs::normalize_id;
pub use crate::application::character_inputs::{
    CharacterAliasInput, CharacterAttributeInput, CreateCharacterInput,
    ReorderCharacterGroupsInput, ReorderCharactersInput, UpdateCharacterInput,
};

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

async fn update_conflict(pool: &SqlitePool, id: &str) -> AppError {
    match CharacterRepository::new(pool).get_any(id).await {
        Ok(Some(character)) if character.deleted_at.is_none() => {
            revision_conflict(character.revision)
        }
        _ => character_not_found(),
    }
}

#[cfg(test)]
#[path = "characters_tests.rs"]
mod tests;
