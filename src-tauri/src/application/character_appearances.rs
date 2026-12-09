use sqlx::SqlitePool;

use crate::application::characters::{ensure_work_active, normalize_id};
use crate::domain::character::parse_aliases_json;
use crate::domain::character_appearance::{
    CharacterAppearance, CharacterAppearanceOverview, NewCharacterAppearance,
};
use crate::error::AppError;
use crate::infrastructure::database::repositories::character_appearance_repository::CharacterAppearanceRepository;
use crate::infrastructure::database::repositories::character_repository::CharacterRepository;

/// 角色出场扫描：按名称与启用识别的别名统计章节命中次数。
pub struct CharacterAppearanceService<'a> {
    pool: &'a SqlitePool,
}

impl<'a> CharacterAppearanceService<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    /// 重新扫描整部作品；先清空旧记录再写入，避免章节删除后残留。
    pub async fn scan(&self, work_id: &str) -> Result<Vec<CharacterAppearanceOverview>, AppError> {
        let work_id = normalize_id(work_id, "作品 ID")?;
        ensure_work_active(self.pool, &work_id).await?;

        let documents = CharacterAppearanceRepository::new(self.pool)
            .list_documents_for_work(&work_id)
            .await?;
        let targets = CharacterRepository::new(self.pool)
            .list_scan_targets(&work_id)
            .await?;
        let mut rows = Vec::new();

        for target in targets {
            let mut words = vec![target.name.trim().to_string()];
            let aliases = parse_aliases_json(&target.aliases_json).map_err(|_| {
                AppError::business("CHARACTER_INVALID_INPUT", "角色别名已损坏，无法读取")
            })?;

            for alias in aliases {
                if alias.recognize {
                    words.push(alias.name.trim().to_string());
                }
            }

            words.retain(|word| !word.is_empty());
            dedupe_case_insensitive(&mut words);

            if words.is_empty() {
                continue;
            }

            for document in &documents {
                let (occurrence_count, first_offset) =
                    count_occurrences(&document.content_text, &words);

                if occurrence_count == 0 {
                    continue;
                }

                rows.push(NewCharacterAppearance {
                    character_id: target.id.clone(),
                    document_id: document.id.clone(),
                    work_id: work_id.clone(),
                    occurrence_count,
                    first_offset,
                });
            }
        }

        let mut tx = self.pool.begin().await?;
        CharacterAppearanceRepository::replace_for_work_in(&mut tx, &work_id, &rows).await?;
        tx.commit().await?;

        self.overview(&work_id).await
    }

    pub async fn overview(
        &self,
        work_id: &str,
    ) -> Result<Vec<CharacterAppearanceOverview>, AppError> {
        let work_id = normalize_id(work_id, "作品 ID")?;
        CharacterAppearanceRepository::new(self.pool)
            .overview_for_work(&work_id)
            .await
    }

    pub async fn list_for_character(
        &self,
        character_id: &str,
    ) -> Result<Vec<CharacterAppearance>, AppError> {
        let character_id = normalize_id(character_id, "角色 ID")?;
        CharacterAppearanceRepository::new(self.pool)
            .list_for_character(&character_id)
            .await
    }
}

/// 统计一段正文中所有词的非重叠命中次数与首次字符偏移。
/// 同一角色的名称与别名互相包含时合并区间，避免重复计数。
fn count_occurrences(text: &str, words: &[String]) -> (i64, Option<i64>) {
    if text.is_empty() {
        return (0, None);
    }

    let lower_text = text.to_lowercase();
    let mut ranges: Vec<(usize, usize)> = Vec::new();

    for word in words {
        let lower_word = word.to_lowercase();

        for (start, matched) in lower_text.match_indices(&lower_word) {
            ranges.push((start, start + matched.len()));
        }
    }

    if ranges.is_empty() {
        return (0, None);
    }

    ranges.sort_unstable();

    let mut merged: Vec<(usize, usize)> = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        match merged.last_mut() {
            Some(last) if start <= last.1 => {
                if end > last.1 {
                    last.1 = end;
                }
            }
            _ => merged.push((start, end)),
        }
    }

    let first_offset = merged
        .first()
        .map(|(start, _)| lower_text[..*start].chars().count() as i64);

    (merged.len() as i64, first_offset)
}

fn dedupe_case_insensitive(words: &mut Vec<String>) {
    let mut seen: Vec<String> = Vec::new();

    words.retain(|word| {
        let key = word.to_lowercase();
        if seen.iter().any(|existing| existing == &key) {
            return false;
        }
        seen.push(key);
        true
    });
}

#[cfg(test)]
#[path = "character_appearances_tests.rs"]
mod tests;
