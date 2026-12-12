use std::path::{Component, Path, PathBuf};

use crate::error::AppError;

/// 应用资料库的目录布局。所有目录在启动时创建。
#[derive(Debug, Clone)]
pub struct StorageLayout {
    pub root: PathBuf,
    pub system_root: PathBuf,
    pub database_dir: PathBuf,
    pub library_dir: PathBuf,
    pub books_dir: PathBuf,
    pub attachments_dir: PathBuf,
    pub covers_dir: PathBuf,
    #[allow(dead_code)]
    pub backgrounds_dir: PathBuf,
    #[allow(dead_code)]
    pub exports_dir: PathBuf,
    pub cache_dir: PathBuf,
    pub backups_dir: PathBuf,
    #[allow(dead_code)]
    pub logs_dir: PathBuf,
}

impl StorageLayout {
    /// 使用默认系统数据目录与资料库目录创建布局；主要供测试与默认路径使用。
    #[allow(dead_code)]
    pub fn create(app_data_dir: &Path) -> Result<Self, AppError> {
        Self::create_with_roots(app_data_dir, None, None)
    }

    /// 使用自定义资料库根目录创建布局；数据库、缓存、备份与日志仍位于应用数据目录。
    #[allow(dead_code)]
    pub fn create_with_library_root(
        app_data_dir: &Path,
        library_root: Option<PathBuf>,
    ) -> Result<Self, AppError> {
        Self::create_with_roots(app_data_dir, None, library_root)
    }

    /// 使用自定义系统数据目录与资料库目录创建布局。
    pub fn create_with_roots(
        app_data_dir: &Path,
        system_root: Option<PathBuf>,
        library_root: Option<PathBuf>,
    ) -> Result<Self, AppError> {
        let root = app_data_dir.to_path_buf();
        let custom_system_root = system_root.is_some();
        let custom_library_root = library_root.is_some();
        let system_root = system_root.unwrap_or_else(|| root.clone());
        let library_dir = library_root.unwrap_or_else(|| root.join("library"));

        if !system_root.is_absolute() {
            return Err(AppError::business(
                "STORAGE_SYSTEM_ROOT_INVALID",
                "系统数据目录必须是绝对路径",
            ));
        }

        if !library_dir.is_absolute() {
            return Err(AppError::business(
                "STORAGE_LIBRARY_ROOT_INVALID",
                "资料库目录必须是绝对路径",
            ));
        }

        let database_dir = system_root.join("database");
        let cache_dir = system_root.join("cache");
        let backups_dir = system_root.join("backups");
        let logs_dir = system_root.join("logs");

        if system_root.starts_with(&library_dir) {
            return Err(AppError::business(
                "STORAGE_SYSTEM_ROOT_INVALID",
                "系统数据目录不能位于资料库目录内部",
            ));
        }

        for reserved in [&database_dir, &cache_dir, &backups_dir, &logs_dir] {
            if library_dir == *reserved
                || library_dir.starts_with(reserved)
                || reserved.starts_with(&library_dir)
            {
                return Err(AppError::business(
                    "STORAGE_LIBRARY_ROOT_INVALID",
                    "资料库目录不能与数据库、缓存、备份或日志目录互相包含",
                ));
            }
        }

        if custom_system_root && !system_root.is_dir() {
            return Err(AppError::business(
                "STORAGE_SYSTEM_ROOT_MISSING",
                "系统数据目录不存在，请检查磁盘是否已连接",
            ));
        }

        if custom_system_root && !system_root.join("database/app.sqlite").is_file() {
            return Err(AppError::business(
                "STORAGE_SYSTEM_ROOT_MISSING",
                "系统数据目录缺少数据库文件，请检查磁盘或恢复原数据",
            ));
        }

        if custom_library_root && !library_dir.is_dir() {
            return Err(AppError::business(
                "STORAGE_LIBRARY_ROOT_MISSING",
                "资料库目录不存在，请检查磁盘是否已连接",
            ));
        }

        let books_dir = library_dir.join("books");
        let attachments_dir = library_dir.join("attachments");
        let covers_dir = library_dir.join("covers");
        let backgrounds_dir = library_dir.join("backgrounds");
        let exports_dir = library_dir.join("exports");

        for dir in [
            &system_root,
            &database_dir,
            &library_dir,
            &books_dir,
            &attachments_dir,
            &covers_dir,
            &backgrounds_dir,
            &exports_dir,
            &cache_dir,
            &backups_dir,
            &logs_dir,
        ] {
            std::fs::create_dir_all(dir)?;
        }

        Ok(Self {
            root,
            system_root,
            database_dir,
            library_dir,
            books_dir,
            attachments_dir,
            covers_dir,
            backgrounds_dir,
            exports_dir,
            cache_dir,
            backups_dir,
            logs_dir,
        })
    }

    /// 解析 library 内的相对路径，拒绝绝对路径与 `..`。
    pub fn resolve_in_library(&self, relative: &str) -> Result<PathBuf, AppError> {
        resolve_within(&self.library_dir, relative)
    }

    /// 解析资料库根目录内的相对路径，拒绝绝对路径与 `..`。
    #[allow(dead_code)]
    pub fn resolve_in_root(&self, relative: &str) -> Result<PathBuf, AppError> {
        resolve_within(&self.root, relative)
    }
}

pub(crate) fn resolve_within(base: &Path, relative: &str) -> Result<PathBuf, AppError> {
    let rel = Path::new(relative);

    if rel.is_absolute() {
        return Err(AppError::business(
            "STORAGE_PATH_ESCAPE",
            "不允许使用绝对路径",
        ));
    }

    for component in rel.components() {
        match component {
            Component::ParentDir | Component::RootDir => {
                return Err(AppError::business(
                    "STORAGE_PATH_ESCAPE",
                    "路径不得包含 .. 或根目录",
                ));
            }
            #[cfg(windows)]
            Component::Prefix(_) => {
                return Err(AppError::business(
                    "STORAGE_PATH_ESCAPE",
                    "路径不得包含盘符",
                ));
            }
            _ => {}
        }
    }

    let target = base.join(rel);
    ensure_within_base(base, &target)?;

    Ok(target)
}

/// 通过 canonicalize 校验目标仍在资料库内，防止符号链接等绕过词法检查。
/// 目标可能尚未创建，因此向上查找最近的已存在祖先。
fn ensure_within_base(base: &Path, target: &Path) -> Result<(), AppError> {
    let canonical_base = std::fs::canonicalize(base).unwrap_or_else(|_| base.to_path_buf());
    let mut probe = target;

    loop {
        if let Ok(canonical) = std::fs::canonicalize(probe) {
            if canonical.starts_with(&canonical_base) {
                return Ok(());
            }

            return Err(AppError::business(
                "STORAGE_PATH_ESCAPE",
                "路径解析后超出资料库目录",
            ));
        }

        match probe.parent() {
            Some(parent) if parent.starts_with(base) => probe = parent,
            _ => {
                return Err(AppError::business(
                    "STORAGE_PATH_ESCAPE",
                    "路径解析后超出资料库目录",
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-layout-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout should be created")
    }

    #[test]
    fn uses_custom_library_root() {
        let root = std::env::temp_dir().join(format!("ripple-layout-{}", Uuid::new_v4()));
        let custom = root.join("custom-library");
        std::fs::create_dir_all(&custom).expect("custom dir");
        let layout = StorageLayout::create_with_library_root(&root, Some(custom.clone()))
            .expect("custom layout");

        assert_eq!(layout.library_dir, custom);
        assert!(layout.books_dir.starts_with(&layout.library_dir));
        assert!(layout.database_dir.starts_with(&layout.root));
        assert!(!layout.database_dir.starts_with(&layout.library_dir));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn uses_custom_system_root_without_moving_library() {
        let root = std::env::temp_dir().join(format!("ripple-layout-{}", Uuid::new_v4()));
        let system = root.join("custom-system");
        std::fs::create_dir_all(system.join("database")).expect("system dir");
        std::fs::write(system.join("database/app.sqlite"), b"db").expect("db");
        let layout = StorageLayout::create_with_roots(&root, Some(system.clone()), None)
            .expect("custom system layout");

        assert_eq!(layout.system_root, system);
        assert!(layout.database_dir.starts_with(&layout.system_root));
        assert!(layout.cache_dir.starts_with(&layout.system_root));
        assert!(layout.backups_dir.starts_with(&layout.system_root));
        assert_eq!(layout.library_dir, root.join("library"));

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn rejects_system_root_inside_library() {
        let root = std::env::temp_dir().join(format!("ripple-layout-{}", Uuid::new_v4()));
        let library = root.join("library");
        let system = library.join("system");

        let error = StorageLayout::create_with_roots(&root, Some(system), Some(library))
            .expect_err("system inside library");
        assert_eq!(error.code(), "STORAGE_SYSTEM_ROOT_INVALID");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_library_root_overlapping_reserved_dirs() {
        let root = std::env::temp_dir().join(format!("ripple-layout-{}", Uuid::new_v4()));

        let error = StorageLayout::create_with_library_root(&root, Some(root.clone()))
            .expect_err("app root should not be library root");
        assert_eq!(error.code(), "STORAGE_SYSTEM_ROOT_INVALID");

        let error = StorageLayout::create_with_library_root(&root, Some(root.join("database")))
            .expect_err("database should not be library root");
        assert_eq!(error.code(), "STORAGE_LIBRARY_ROOT_INVALID");

        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_parent_dir() {
        let layout = temp_layout();
        let result = layout.resolve_in_library("books/../../outside.epub");
        assert!(result.is_err());
        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn resolves_relative_path() {
        let layout = temp_layout();
        let path = layout
            .resolve_in_library("books/example.epub")
            .expect("relative path should resolve");
        assert!(path.starts_with(&layout.books_dir));
        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn resolves_nonexistent_nested_path_inside_library() {
        let layout = temp_layout();
        let path = layout
            .resolve_in_library("books/new-book/chapter-1.xhtml")
            .expect("nonexistent nested path should resolve");
        assert!(path.starts_with(&layout.books_dir));
        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlink_escape() {
        use std::os::unix::fs::symlink;

        let layout = temp_layout();
        let outside = layout.root.join("outside");
        std::fs::create_dir_all(&outside).expect("outside dir");
        symlink(&outside, layout.library_dir.join("link")).expect("symlink");

        let result = layout.resolve_in_library("link/escaped.epub");
        assert!(result.is_err());
        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
