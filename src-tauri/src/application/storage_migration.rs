use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::error::AppError;
use crate::infrastructure::filesystem::disk::available_bytes;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::location;

const FREE_SPACE_MARGIN_BYTES: u64 = 64 * 1024 * 1024;
const STAGING_PREFIX: &str = ".ripple-migration-";

#[derive(Debug)]
pub struct LibraryMigrationSummary {
    pub target: PathBuf,
    pub files: usize,
    pub bytes: u64,
    pub source_removal_scheduled: bool,
}

pub struct StorageMigrationService<'a> {
    storage: &'a StorageLayout,
}

impl<'a> StorageMigrationService<'a> {
    pub fn new(storage: &'a StorageLayout) -> Self {
        Self { storage }
    }

    pub fn migrate(
        &self,
        target_path: &str,
        remove_source: bool,
    ) -> Result<LibraryMigrationSummary, AppError> {
        let target = validate_target(target_path, self.storage)?;
        let (source_files, source_bytes) = collect_stats(&self.storage.library_dir)?;

        if let Some(free) = available_bytes(&target) {
            let required = source_bytes.saturating_add(FREE_SPACE_MARGIN_BYTES);

            if free < required {
                return Err(invalid("目标磁盘可用空间不足"));
            }
        }

        let staging = target.join(format!("{STAGING_PREFIX}{}", Uuid::new_v4()));
        std::fs::create_dir_all(&staging)?;

        let result =
            self.copy_and_switch(&staging, &target, source_files, source_bytes, remove_source);

        if result.is_err() {
            clear_directory(&target);
        }

        result
    }

    fn copy_and_switch(
        &self,
        staging: &Path,
        target: &Path,
        source_files: usize,
        source_bytes: u64,
        remove_source: bool,
    ) -> Result<LibraryMigrationSummary, AppError> {
        let mut copied_files = 0;
        let mut copied_bytes = 0;
        copy_tree(
            &self.storage.library_dir,
            staging,
            &mut copied_files,
            &mut copied_bytes,
        )?;

        if copied_files != source_files || copied_bytes != source_bytes {
            return Err(invalid("资料库在复制过程中发生变化，请保存后重试"));
        }

        move_contents(staging, target)?;
        std::fs::remove_dir_all(staging)?;

        if let Err(error) = location::write_library_root(&self.storage.root, target) {
            clear_directory(target);
            return Err(error);
        }

        let source_removal_scheduled = if remove_source {
            match location::schedule_library_cleanup(
                &self.storage.root,
                target,
                &self.storage.library_dir,
            ) {
                Ok(()) => true,
                Err(error) => {
                    tracing::warn!(%error, "failed to schedule old library cleanup");
                    false
                }
            }
        } else {
            false
        };

        Ok(LibraryMigrationSummary {
            target: target.to_path_buf(),
            files: copied_files,
            bytes: copied_bytes,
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
    let source =
        std::path::absolute(&storage.library_dir).map_err(|_| invalid("无法解析当前资料库目录"))?;
    let target_canonical = std::fs::canonicalize(&target).unwrap_or_else(|_| target.clone());
    let source_canonical = std::fs::canonicalize(&source).unwrap_or_else(|_| source.clone());

    if !target.is_dir() {
        return Err(invalid("目标目录不存在"));
    }

    if target_canonical == source_canonical || target_canonical.starts_with(&source_canonical) {
        return Err(invalid("目标目录不能位于当前资料库内部"));
    }

    for reserved in [
        storage.database_dir.clone(),
        storage.cache_dir.clone(),
        storage.backups_dir.clone(),
        storage.logs_dir.clone(),
    ] {
        if target == reserved || target.starts_with(&reserved) || reserved.starts_with(&target) {
            return Err(invalid(
                "目标目录不能与数据库、缓存、备份或日志目录互相包含",
            ));
        }
    }

    if std::fs::read_dir(&target)?.next().is_some() {
        return Err(invalid("请选择空目录作为新的资料库位置"));
    }

    let probe = target.join(format!(".ripple-write-{}", Uuid::new_v4()));
    std::fs::write(&probe, b"ok")?;
    std::fs::remove_file(probe)?;

    Ok(target)
}

fn collect_stats(directory: &Path) -> Result<(usize, u64), AppError> {
    let mut files = 0;
    let mut bytes = 0;
    collect_stats_into(directory, &mut files, &mut bytes)?;
    Ok((files, bytes))
}

fn collect_stats_into(
    directory: &Path,
    files: &mut usize,
    bytes: &mut u64,
) -> Result<(), AppError> {
    for entry in std::fs::read_dir(directory)? {
        let entry = entry?;
        let file_type = entry.file_type()?;

        if file_type.is_symlink() {
            return Err(invalid("资料库包含符号链接，暂不支持迁移"));
        }

        if file_type.is_dir() {
            collect_stats_into(&entry.path(), files, bytes)?;
        } else if file_type.is_file() {
            *files += 1;
            *bytes = bytes.saturating_add(entry.metadata()?.len());
        }
    }

    Ok(())
}

fn copy_tree(
    source: &Path,
    target: &Path,
    files: &mut usize,
    bytes: &mut u64,
) -> Result<(), AppError> {
    std::fs::create_dir_all(target)?;

    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        let file_type = entry.file_type()?;

        if file_type.is_symlink() {
            return Err(invalid("资料库包含符号链接，暂不支持迁移"));
        }

        let destination = target.join(entry.file_name());

        if file_type.is_dir() {
            copy_tree(&entry.path(), &destination, files, bytes)?;
        } else if file_type.is_file() {
            std::fs::copy(entry.path(), &destination)?;
            *files += 1;
            *bytes = bytes.saturating_add(entry.metadata()?.len());
        }
    }

    Ok(())
}

fn move_contents(source: &Path, target: &Path) -> Result<(), AppError> {
    for entry in std::fs::read_dir(source)? {
        let entry = entry?;
        std::fs::rename(entry.path(), target.join(entry.file_name()))?;
    }

    Ok(())
}

fn clear_directory(directory: &Path) {
    let Ok(entries) = std::fs::read_dir(directory) else {
        return;
    };

    for entry in entries.flatten() {
        let path = entry.path();
        let file_type = entry.file_type();

        if file_type.map(|value| value.is_dir()).unwrap_or(false) {
            let _ = std::fs::remove_dir_all(path);
        } else {
            let _ = std::fs::remove_file(path);
        }
    }
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("STORAGE_MIGRATION_INVALID", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-migration-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    fn write_sample(layout: &StorageLayout) {
        std::fs::write(layout.books_dir.join("book.txt"), b"book").expect("book");
        std::fs::write(layout.covers_dir.join("cover.png"), b"cover").expect("cover");
        std::fs::create_dir_all(layout.attachments_dir.join("nested")).expect("nested");
        std::fs::write(layout.attachments_dir.join("nested/image.png"), b"image").expect("image");
    }

    #[test]
    fn migrates_library_to_empty_target_and_writes_pointer() {
        let layout = temp_layout();
        write_sample(&layout);
        let target = layout.root.join("relocated-library");
        std::fs::create_dir_all(&target).expect("target");

        let summary = StorageMigrationService::new(&layout)
            .migrate(&target.to_string_lossy(), false)
            .expect("migrate");

        assert_eq!(summary.files, 3);
        assert!(target.join("books/book.txt").is_file());
        assert!(target.join("covers/cover.png").is_file());
        assert!(target.join("attachments/nested/image.png").is_file());
        assert!(layout.books_dir.join("book.txt").is_file());
        assert_eq!(
            location::read_library_root(&layout.root),
            Some(target.clone())
        );

        let reopened =
            StorageLayout::create_with_library_root(&layout.root, Some(target)).expect("reopen");
        assert!(reopened.books_dir.join("book.txt").is_file());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn schedules_old_library_cleanup_after_switch() {
        let layout = temp_layout();
        write_sample(&layout);
        let target = layout.root.join("relocated-cleanup");
        std::fs::create_dir_all(&target).expect("target");

        let summary = StorageMigrationService::new(&layout)
            .migrate(&target.to_string_lossy(), true)
            .expect("migrate");

        assert!(summary.source_removal_scheduled);
        assert!(layout.books_dir.join("book.txt").is_file());
        assert!(target.join("books/book.txt").is_file());
        assert!(layout.root.join(location::LIBRARY_CLEANUP_FILE).is_file());

        location::run_library_cleanup(&layout.root, &target).expect("cleanup");
        assert!(!layout.library_dir.exists());
        assert!(!layout.root.join(location::LIBRARY_CLEANUP_FILE).exists());

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn rejects_non_empty_target_and_inside_library() {
        let layout = temp_layout();
        write_sample(&layout);
        let target = layout.root.join("target");
        std::fs::create_dir_all(&target).expect("target");
        std::fs::write(target.join("existing.txt"), b"existing").expect("existing");

        let error = StorageMigrationService::new(&layout)
            .migrate(&target.to_string_lossy(), false)
            .expect_err("non-empty target");
        assert_eq!(error.code(), "STORAGE_MIGRATION_INVALID");

        let inside = layout.books_dir.join("relocated");
        std::fs::create_dir_all(&inside).expect("inside");
        let error = StorageMigrationService::new(&layout)
            .migrate(&inside.to_string_lossy(), false)
            .expect_err("inside library");
        assert_eq!(error.code(), "STORAGE_MIGRATION_INVALID");

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
