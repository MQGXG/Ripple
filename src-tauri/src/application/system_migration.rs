use std::path::{Path, PathBuf};

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::error::AppError;
use crate::infrastructure::database::repositories::backup_repository::BackupRepository;
use crate::infrastructure::filesystem::disk::available_bytes;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::location;
use crate::infrastructure::filesystem::tree;

const FREE_SPACE_MARGIN_BYTES: u64 = 128 * 1024 * 1024;

#[derive(Debug)]
pub struct SystemMigrationSummary {
    pub target: PathBuf,
    pub database_bytes: u64,
    pub backup_files: usize,
    pub backup_bytes: u64,
    pub source_removal_scheduled: bool,
}

pub struct SystemMigrationService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> SystemMigrationService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    pub async fn migrate(
        &self,
        target_path: &str,
        remove_source: bool,
    ) -> Result<SystemMigrationSummary, AppError> {
        let target = validate_target(target_path, self.storage)?;
        let database_bytes = std::fs::metadata(self.storage.database_dir.join("app.sqlite"))
            .map(|metadata| metadata.len())
            .unwrap_or(0);
        let (backup_files, backup_bytes) = tree::collect_stats(&self.storage.backups_dir)?;

        if let Some(free) = available_bytes(&target) {
            let required = database_bytes
                .saturating_add(backup_bytes)
                .saturating_add(FREE_SPACE_MARGIN_BYTES);

            if free < required {
                return Err(invalid("目标磁盘可用空间不足"));
            }
        }

        let result = self
            .copy_and_switch(&target, remove_source, backup_files, backup_bytes)
            .await;

        if result.is_err() {
            tree::clear_directory(&target);
        }

        result
    }

    async fn copy_and_switch(
        &self,
        target: &Path,
        remove_source: bool,
        source_backup_files: usize,
        source_backup_bytes: u64,
    ) -> Result<SystemMigrationSummary, AppError> {
        let database_dir = target.join("database");
        let cache_dir = target.join("cache");
        let backups_dir = target.join("backups");
        let logs_dir = target.join("logs");

        for dir in [&database_dir, &cache_dir, &backups_dir, &logs_dir] {
            std::fs::create_dir_all(dir)?;
        }

        let target_database = database_dir.join("app.sqlite");
        BackupRepository::new(self.pool)
            .snapshot_into(&target_database)
            .await?;
        let database_bytes = std::fs::metadata(&target_database)?.len();

        if database_bytes == 0 {
            return Err(invalid("数据库快照为空"));
        }

        let mut copied_files = 0;
        let mut copied_bytes = 0;
        tree::copy_contents(
            &self.storage.backups_dir,
            &backups_dir,
            &mut copied_files,
            &mut copied_bytes,
        )?;

        if copied_files != source_backup_files || copied_bytes != source_backup_bytes {
            return Err(invalid("备份目录在复制过程中发生变化，请保存后重试"));
        }

        if let Err(error) = location::write_system_root(&self.storage.root, target) {
            tree::clear_directory(target);
            return Err(error);
        }

        let source_removal_scheduled = if remove_source {
            match location::schedule_system_cleanup(
                &self.storage.root,
                target,
                &self.storage.system_root,
            ) {
                Ok(()) => true,
                Err(error) => {
                    tracing::warn!(%error, "failed to schedule old system data cleanup");
                    false
                }
            }
        } else {
            false
        };

        Ok(SystemMigrationSummary {
            target: target.to_path_buf(),
            database_bytes,
            backup_files: copied_files,
            backup_bytes: copied_bytes,
            source_removal_scheduled,
        })
    }
}

fn validate_target(target_path: &str, storage: &StorageLayout) -> Result<PathBuf, AppError> {
    let trimmed = target_path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > 4_096 {
        return Err(invalid("目标目录无效"));
    }

    let path = PathBuf::from(trimmed);

    if !path.is_absolute() {
        return Err(invalid("目标目录必须是绝对路径"));
    }

    let target = std::path::absolute(&path).map_err(|_| invalid("无法解析目标目录"))?;

    if !target.is_dir() {
        return Err(invalid("目标目录不存在"));
    }

    let current_system = normalize(&storage.system_root);
    let current_library = normalize(&storage.library_dir);
    let app_data = normalize(&storage.root);
    let target_canonical = std::fs::canonicalize(&target).unwrap_or_else(|_| target.clone());
    let system_canonical =
        std::fs::canonicalize(&current_system).unwrap_or_else(|_| current_system.clone());
    let library_canonical =
        std::fs::canonicalize(&current_library).unwrap_or_else(|_| current_library.clone());

    if target_canonical == system_canonical
        || target_canonical.starts_with(&system_canonical)
        || system_canonical.starts_with(&target_canonical)
    {
        return Err(invalid("目标目录不能与当前系统数据目录互相包含"));
    }

    if target_canonical == library_canonical
        || target_canonical.starts_with(&library_canonical)
        || library_canonical.starts_with(&target_canonical)
    {
        return Err(invalid("目标目录不能与资料库目录互相包含"));
    }

    if target == app_data || app_data.starts_with(&target) {
        return Err(invalid("目标目录不能是应用数据目录或其上级目录"));
    }

    if std::fs::read_dir(&target)?.next().is_some() {
        return Err(invalid("请选择空目录作为新的系统数据位置"));
    }

    let probe = target.join(format!(".ripple-write-{}", Uuid::new_v4()));
    std::fs::write(&probe, b"ok")?;
    std::fs::remove_file(probe)?;

    Ok(target)
}

fn normalize(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("STORAGE_SYSTEM_MIGRATION_INVALID", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::infrastructure::database::pool::init_pool;
    use uuid::Uuid;

    async fn test_layout() -> (StorageLayout, SqlitePool) {
        let root = std::env::temp_dir().join(format!("ripple-system-migration-{}", Uuid::new_v4()));
        let storage = StorageLayout::create(&root).expect("layout");
        let pool = init_pool(&storage.database_dir.join("app.sqlite"))
            .await
            .expect("pool");
        (storage, pool)
    }

    fn temp_target() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ripple-system-target-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("target");
        dir
    }

    #[tokio::test]
    async fn migrates_database_and_backups() {
        let (layout, pool) = test_layout().await;
        std::fs::write(layout.backups_dir.join("backup.zip"), b"backup").expect("backup");
        let target = temp_target();

        let summary = SystemMigrationService::new(&pool, &layout)
            .migrate(&target.to_string_lossy(), false)
            .await
            .expect("migrate");

        assert!(summary.database_bytes > 0);
        assert_eq!(summary.backup_files, 1);
        assert!(target.join("database/app.sqlite").is_file());
        assert!(target.join("backups/backup.zip").is_file());
        assert_eq!(
            location::read_system_root(&layout.root),
            Some(target.clone())
        );
        assert!(layout.database_dir.join("app.sqlite").is_file());

        pool.close().await;
        let reopened = StorageLayout::create_with_roots(&layout.root, Some(target.clone()), None)
            .expect("reopen");
        assert!(reopened.database_dir.join("app.sqlite").is_file());

        let _ = std::fs::remove_dir_all(&layout.root);
        let _ = std::fs::remove_dir_all(&target);
    }

    #[tokio::test]
    async fn schedules_old_system_cleanup_without_touching_library() {
        let (layout, pool) = test_layout().await;
        std::fs::write(layout.backups_dir.join("backup.zip"), b"backup").expect("backup");
        let target = temp_target();

        let summary = SystemMigrationService::new(&pool, &layout)
            .migrate(&target.to_string_lossy(), true)
            .await
            .expect("migrate");

        assert!(summary.source_removal_scheduled);
        assert!(layout.database_dir.is_dir());
        assert!(layout.root.join(location::SYSTEM_CLEANUP_FILE).is_file());

        pool.close().await;
        location::run_system_cleanup(&layout.root, &target).expect("cleanup");

        assert!(!layout.database_dir.exists());
        assert!(!layout.cache_dir.exists());
        assert!(!layout.backups_dir.exists());
        assert!(!layout.logs_dir.exists());
        assert!(layout.library_dir.is_dir());

        let _ = std::fs::remove_dir_all(&layout.root);
        let _ = std::fs::remove_dir_all(&target);
    }

    #[tokio::test]
    async fn rejects_non_empty_target() {
        let (layout, pool) = test_layout().await;
        let target = temp_target();
        std::fs::write(target.join("keep.txt"), b"keep").expect("file");

        let error = SystemMigrationService::new(&pool, &layout)
            .migrate(&target.to_string_lossy(), false)
            .await
            .expect_err("non-empty");
        assert_eq!(error.code(), "STORAGE_SYSTEM_MIGRATION_INVALID");

        pool.close().await;
        let _ = std::fs::remove_dir_all(&layout.root);
        let _ = std::fs::remove_dir_all(&target);
    }
}
