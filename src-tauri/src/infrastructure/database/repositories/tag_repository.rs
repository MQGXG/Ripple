use std::collections::HashMap;

use sqlx::{SqliteConnection, SqlitePool};
use uuid::Uuid;

use crate::domain::tag::{Tag, TagUsage};
use crate::error::AppError;

#[derive(sqlx::FromRow)]
struct TagRow {
    id: String,
    name: String,
    created_at: String,
}

impl From<TagRow> for Tag {
    fn from(row: TagRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            created_at: row.created_at,
        }
    }
}

#[derive(sqlx::FromRow)]
struct TagUsageRow {
    id: String,
    name: String,
    created_at: String,
    usage_count: i64,
}

#[derive(sqlx::FromRow)]
struct EntityTagRow {
    entity_id: String,
    tag_id: String,
    name: String,
    created_at: String,
}

pub struct TagRepository<'a> {
    pool: &'a SqlitePool,
}

impl<'a> TagRepository<'a> {
    pub fn new(pool: &'a SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn list_usage(&self, entity_type: &str) -> Result<Vec<TagUsage>, AppError> {
        // Entity type is validated by the application service before reaching here.
        let source_table = match entity_type {
            "note" => "notes",
            _ => "excerpts",
        };

        let sql = format!(
            "SELECT t.id, t.name, t.created_at,
                    (SELECT COUNT(*)
                     FROM entity_tags et
                     JOIN {source_table} e ON e.id = et.entity_id
                     WHERE et.tag_id = t.id
                       AND et.entity_type = ?
                       AND e.deleted_at IS NULL) AS usage_count
             FROM tags t
             WHERE usage_count > 0
             ORDER BY usage_count DESC, t.name COLLATE NOCASE ASC"
        );

        let rows: Vec<TagUsageRow> = sqlx::query_as(&sql)
            .bind(entity_type)
            .fetch_all(self.pool)
            .await?;

        Ok(rows
            .into_iter()
            .map(|row| TagUsage {
                tag: Tag {
                    id: row.id,
                    name: row.name,
                    created_at: row.created_at,
                },
                count: row.usage_count,
            })
            .collect())
    }

    pub async fn tags_for_entities(
        &self,
        entity_type: &str,
        entity_ids: &[String],
    ) -> Result<HashMap<String, Vec<Tag>>, AppError> {
        let mut grouped: HashMap<String, Vec<Tag>> = HashMap::new();

        if entity_ids.is_empty() {
            return Ok(grouped);
        }

        let placeholders = vec!["?"; entity_ids.len()].join(", ");
        let sql = format!(
            "SELECT et.entity_id, t.id AS tag_id, t.name, t.created_at
             FROM entity_tags et
             JOIN tags t ON t.id = et.tag_id
             WHERE et.entity_type = ? AND et.entity_id IN ({placeholders})
             ORDER BY t.name COLLATE NOCASE ASC"
        );

        let mut query = sqlx::query_as::<_, EntityTagRow>(&sql).bind(entity_type);

        for id in entity_ids {
            query = query.bind(id);
        }

        for row in query.fetch_all(self.pool).await? {
            grouped.entry(row.entity_id).or_default().push(Tag {
                id: row.tag_id,
                name: row.name,
                created_at: row.created_at,
            });
        }

        Ok(grouped)
    }

    #[cfg(test)]
    pub async fn replace_entity_tags(
        &self,
        entity_type: &str,
        entity_id: &str,
        names: &[String],
        now: &str,
    ) -> Result<Vec<Tag>, AppError> {
        let mut transaction = self.pool.begin().await?;
        let tags =
            Self::replace_entity_tags_in(&mut transaction, entity_type, entity_id, names, now)
                .await?;
        transaction.commit().await?;

        Ok(tags)
    }

    /// 在调用方给定的事务连接内替换实体标签，不自行开启或提交事务，
    /// 便于与笔记、摘录等跨表写入组成单一原子操作。
    pub async fn replace_entity_tags_in(
        conn: &mut SqliteConnection,
        entity_type: &str,
        entity_id: &str,
        names: &[String],
        now: &str,
    ) -> Result<Vec<Tag>, AppError> {
        let mut tags = Vec::with_capacity(names.len());

        for name in names {
            let existing: Option<TagRow> = sqlx::query_as(
                "SELECT id, name, created_at FROM tags WHERE name = ? COLLATE NOCASE",
            )
            .bind(name)
            .fetch_optional(&mut *conn)
            .await?;

            let tag = match existing {
                Some(row) => Tag::from(row),
                None => {
                    let tag = Tag {
                        id: Uuid::new_v4().to_string(),
                        name: name.clone(),
                        created_at: now.to_string(),
                    };

                    sqlx::query(
                        "INSERT INTO tags (id, name, color, created_at) VALUES (?, ?, NULL, ?)",
                    )
                    .bind(&tag.id)
                    .bind(&tag.name)
                    .bind(&tag.created_at)
                    .execute(&mut *conn)
                    .await?;

                    tag
                }
            };

            sqlx::query(
                "INSERT OR IGNORE INTO entity_tags (id, tag_id, entity_type, entity_id, created_at)
                 VALUES (?, ?, ?, ?, ?)",
            )
            .bind(Uuid::new_v4().to_string())
            .bind(&tag.id)
            .bind(entity_type)
            .bind(entity_id)
            .bind(now)
            .execute(&mut *conn)
            .await?;

            tags.push(tag);
        }

        if tags.is_empty() {
            sqlx::query("DELETE FROM entity_tags WHERE entity_type = ? AND entity_id = ?")
                .bind(entity_type)
                .bind(entity_id)
                .execute(&mut *conn)
                .await?;
        } else {
            let placeholders = vec!["?"; tags.len()].join(", ");
            let sql = format!(
                "DELETE FROM entity_tags
                 WHERE entity_type = ? AND entity_id = ? AND tag_id NOT IN ({placeholders})"
            );
            let mut query = sqlx::query(&sql).bind(entity_type).bind(entity_id);

            for tag in &tags {
                query = query.bind(&tag.id);
            }

            query.execute(&mut *conn).await?;
        }

        sqlx::query("DELETE FROM tags WHERE id NOT IN (SELECT tag_id FROM entity_tags)")
            .execute(&mut *conn)
            .await?;

        tags.sort_by(|left, right| {
            left.name
                .to_lowercase()
                .cmp(&right.name.to_lowercase())
                .then_with(|| left.name.cmp(&right.name))
        });

        Ok(tags)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memory database");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations");

        for (id, title) in [("book-1", "观澜"), ("book-2", "知微")] {
            sqlx::query(
                "INSERT INTO books
                 (id, title, authors_json, source_format, is_favorite, created_at, updated_at)
                 VALUES (?, ?, '[]', 'txt', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .bind(title)
            .execute(&pool)
            .await
            .expect("seed book");
        }

        for (id, book_id) in [("e1", "book-1"), ("e2", "book-1")] {
            sqlx::query(
                "INSERT INTO excerpts
                 (id, book_id, source_locator_json, content, created_at, updated_at)
                 VALUES (?, ?, '{}', '摘录', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .bind(book_id)
            .execute(&pool)
            .await
            .expect("seed excerpt");
        }

        for id in ["n1", "n2"] {
            sqlx::query(
                "INSERT INTO notes
                 (id, title, content_json, content_text, created_at, updated_at)
                 VALUES (?, NULL, '{}', '笔记', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            )
            .bind(id)
            .execute(&pool)
            .await
            .expect("seed note");
        }

        pool
    }

    #[tokio::test]
    async fn replaces_tags_reuses_case_insensitive_names_and_prunes_orphans() {
        let pool = test_pool().await;
        let repo = TagRepository::new(&pool);

        let tags = repo
            .replace_entity_tags(
                "excerpt",
                "e1",
                &["阅读".to_string(), "重点".to_string()],
                "2026-02-01T00:00:00Z",
            )
            .await
            .expect("tags");
        assert_eq!(tags.len(), 2);
        assert_eq!(tags[0].name, "重点");
        assert_eq!(tags[1].name, "阅读");
        let reading_tag_id = tags[1].id.clone();

        // Same tag name must not create a second row.
        let tags = repo
            .replace_entity_tags(
                "excerpt",
                "e2",
                &["阅读".to_string()],
                "2026-02-02T00:00:00Z",
            )
            .await
            .expect("tags");
        assert_eq!(tags.len(), 1);
        assert_eq!(tags[0].id, reading_tag_id);
        assert_eq!(tags[0].name, "阅读");

        let usage = repo.list_usage("excerpt").await.expect("usage");
        assert_eq!(usage.len(), 2);
        assert_eq!(usage[0].tag.name, "阅读");
        assert_eq!(usage[0].count, 2);
        assert_eq!(usage[1].tag.name, "重点");
        assert_eq!(usage[1].count, 1);

        // Removing the only user of a tag prunes it.
        repo.replace_entity_tags("excerpt", "e1", &[], "2026-02-03T00:00:00Z")
            .await
            .expect("clear");
        repo.replace_entity_tags("excerpt", "e2", &[], "2026-02-04T00:00:00Z")
            .await
            .expect("clear");

        assert!(repo.list_usage("excerpt").await.expect("usage").is_empty());
    }

    #[tokio::test]
    async fn groups_tags_by_entity() {
        let pool = test_pool().await;
        let repo = TagRepository::new(&pool);

        repo.replace_entity_tags(
            "excerpt",
            "e1",
            &["甲".to_string(), "乙".to_string()],
            "2026-02-01T00:00:00Z",
        )
        .await
        .expect("tags");
        repo.replace_entity_tags("excerpt", "e2", &["乙".to_string()], "2026-02-01T00:00:00Z")
            .await
            .expect("tags");

        let grouped = repo
            .tags_for_entities("excerpt", &["e1".to_string(), "e2".to_string()])
            .await
            .expect("grouped");

        assert_eq!(grouped["e1"].len(), 2);
        assert_eq!(grouped["e2"].len(), 1);
        assert_eq!(grouped["e2"][0].name, "乙");
    }

    #[tokio::test]
    async fn keeps_note_and_excerpt_usage_separate() {
        let pool = test_pool().await;
        let repo = TagRepository::new(&pool);

        repo.replace_entity_tags(
            "excerpt",
            "e1",
            &["共享".to_string()],
            "2026-02-01T00:00:00Z",
        )
        .await
        .expect("excerpt tag");
        repo.replace_entity_tags("note", "n1", &["共享".to_string()], "2026-02-01T00:00:00Z")
            .await
            .expect("note tag");

        let excerpt_usage = repo.list_usage("excerpt").await.expect("excerpt usage");
        assert_eq!(excerpt_usage.len(), 1);
        assert_eq!(excerpt_usage[0].count, 1);

        let note_usage = repo.list_usage("note").await.expect("note usage");
        assert_eq!(note_usage.len(), 1);
        assert_eq!(note_usage[0].tag.id, excerpt_usage[0].tag.id);
        assert_eq!(note_usage[0].count, 1);

        let note_tags = repo
            .tags_for_entities("note", &["n1".to_string()])
            .await
            .expect("note tags");
        assert_eq!(note_tags["n1"].len(), 1);

        // Clearing note tags must not remove the tag still used by an excerpt.
        repo.replace_entity_tags("note", "n1", &[], "2026-02-02T00:00:00Z")
            .await
            .expect("clear note");
        assert!(repo
            .list_usage("note")
            .await
            .expect("note usage")
            .is_empty());
        assert_eq!(
            repo.list_usage("excerpt")
                .await
                .expect("excerpt usage")
                .len(),
            1
        );
    }

    #[tokio::test]
    async fn reuses_ascii_tag_names_case_insensitively() {
        let pool = test_pool().await;
        let repo = TagRepository::new(&pool);

        let first = repo
            .replace_entity_tags(
                "excerpt",
                "e1",
                &["Book".to_string()],
                "2026-02-01T00:00:00Z",
            )
            .await
            .expect("first");
        let second = repo
            .replace_entity_tags(
                "excerpt",
                "e2",
                &["book".to_string()],
                "2026-02-02T00:00:00Z",
            )
            .await
            .expect("second");

        assert_eq!(first.len(), 1);
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].id, first[0].id);

        let usage = repo.list_usage("excerpt").await.expect("usage");
        assert_eq!(usage.len(), 1);
        assert_eq!(usage[0].count, 2);
    }
}
