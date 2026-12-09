use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::characters::{ensure_work_active, normalize_id};
use crate::domain::character_relation::CharacterRelation;
use crate::error::AppError;
use crate::infrastructure::database::repositories::character_relation_repository::CharacterRelationRepository;
use crate::infrastructure::database::repositories::character_repository::CharacterRepository;

const MAX_LABEL_CHARS: usize = 40;
const MAX_DESCRIPTION_CHARS: usize = 2_000;

pub struct CreateCharacterRelationInput {
    pub work_id: String,
    pub from_character_id: String,
    pub to_character_id: String,
    pub label: String,
    pub description: String,
}

pub struct UpdateCharacterRelationInput {
    pub id: String,
    pub label: String,
    pub description: String,
}

pub struct CharacterRelationService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> CharacterRelationService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list(&self, work_id: &str) -> Result<Vec<CharacterRelation>, AppError> {
        let work_id = normalize_id(work_id, "作品 ID")?;
        ensure_work_active(self.pool, &work_id).await?;
        CharacterRelationRepository::new(self.pool)
            .list(&work_id)
            .await
    }

    pub async fn create(
        &self,
        input: CreateCharacterRelationInput,
    ) -> Result<CharacterRelation, AppError> {
        let work_id = normalize_id(&input.work_id, "作品 ID")?;
        let from_id = normalize_id(&input.from_character_id, "角色 ID")?;
        let to_id = normalize_id(&input.to_character_id, "角色 ID")?;
        let label = normalize_label(&input.label)?;
        let description = normalize_description(&input.description)?;
        ensure_work_active(self.pool, &work_id).await?;

        if from_id == to_id {
            return Err(invalid("不能为角色建立与自身的关系"));
        }

        ensure_character_in_work(self.pool, &from_id, &work_id).await?;
        ensure_character_in_work(self.pool, &to_id, &work_id).await?;

        // 无向关系按 ID 规范排序，保证同一对角色只有一条记录。
        let (from_id, to_id) = if from_id < to_id {
            (from_id, to_id)
        } else {
            (to_id, from_id)
        };

        let repository = CharacterRelationRepository::new(self.pool);

        if repository.pair_exists(&work_id, &from_id, &to_id).await? {
            return Err(AppError::business(
                "CHARACTER_RELATION_EXISTS",
                "这两个角色已存在关系",
            ));
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let relation = CharacterRelation {
            id: Uuid::new_v4().to_string(),
            work_id: work_id.clone(),
            from_character_id: from_id,
            to_character_id: to_id,
            from_name: String::new(),
            to_name: String::new(),
            label,
            description,
            sort_order: CharacterRelationRepository::next_sort_order_in(&mut tx, &work_id).await?,
            created_at: now.clone(),
            updated_at: now,
        };

        CharacterRelationRepository::create_in(&mut tx, &relation).await?;
        tx.commit().await?;

        repository
            .get(&relation.id)
            .await?
            .ok_or_else(relation_not_found)
    }

    pub async fn update(
        &self,
        input: UpdateCharacterRelationInput,
    ) -> Result<CharacterRelation, AppError> {
        let id = normalize_id(&input.id, "关系 ID")?;
        let label = normalize_label(&input.label)?;
        let description = normalize_description(&input.description)?;
        let repository = CharacterRelationRepository::new(self.pool);

        if repository.get(&id).await?.is_none() {
            return Err(relation_not_found());
        }

        let now = Utc::now().to_rfc3339();
        let mut tx = self.pool.begin().await?;
        let updated =
            CharacterRelationRepository::update_in(&mut tx, &id, &label, &description, &now)
                .await?;

        if !updated {
            tx.rollback().await?;
            return Err(relation_not_found());
        }

        tx.commit().await?;
        repository.get(&id).await?.ok_or_else(relation_not_found)
    }

    pub async fn delete(&self, id: &str) -> Result<(), AppError> {
        let id = normalize_id(id, "关系 ID")?;
        let mut tx = self.pool.begin().await?;

        if !CharacterRelationRepository::delete_in(&mut tx, &id).await? {
            tx.rollback().await?;
            return Err(relation_not_found());
        }

        tx.commit().await?;
        Ok(())
    }
}

async fn ensure_character_in_work(
    pool: &SqlitePool,
    character_id: &str,
    work_id: &str,
) -> Result<(), AppError> {
    let character = CharacterRepository::new(pool)
        .get(character_id)
        .await?
        .ok_or_else(|| AppError::business("CHARACTER_NOT_FOUND", "角色不存在或已删除"))?;

    if character.work_id != work_id {
        return Err(invalid("角色不属于当前作品"));
    }

    Ok(())
}

fn normalize_label(label: &str) -> Result<String, AppError> {
    let label = label.trim();

    if label.is_empty() {
        return Err(invalid("关系标签不能为空"));
    }

    if label.chars().count() > MAX_LABEL_CHARS {
        return Err(invalid(format!(
            "关系标签不能超过 {MAX_LABEL_CHARS} 个字符"
        )));
    }

    if label.chars().any(char::is_control) {
        return Err(invalid("关系标签包含控制字符"));
    }

    Ok(label.to_string())
}

fn normalize_description(description: &str) -> Result<String, AppError> {
    let description = description.trim();

    if description.chars().count() > MAX_DESCRIPTION_CHARS {
        return Err(invalid(format!(
            "关系描述不能超过 {MAX_DESCRIPTION_CHARS} 个字符"
        )));
    }

    if description.chars().any(|ch| ch.is_control() && ch != '\n') {
        return Err(invalid("关系描述包含控制字符"));
    }

    Ok(description.to_string())
}

fn relation_not_found() -> AppError {
    AppError::business("CHARACTER_RELATION_NOT_FOUND", "角色关系不存在")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("CHARACTER_INVALID_INPUT", message)
}

#[cfg(test)]
#[path = "character_relations_tests.rs"]
mod tests;
