use std::path::{Component, Path, PathBuf};

use crate::error::AppError;

/// 应用资料库的目录布局。所有目录在启动时创建。
#[derive(Debug, Clone)]
pub struct StorageLayout {
    pub root: PathBuf,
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
    pub fn create(app_data_dir: &Path) -> Result<Self, AppError> {
        let root = app_data_dir.to_path_buf();
        let database_dir = root.join("database");
        let library_dir = root.join("library");
        let books_dir = library_dir.join("books");
        let attachments_dir = library_dir.join("attachments");
        let covers_dir = library_dir.join("covers");
        let backgrounds_dir = library_dir.join("backgrounds");
        let exports_dir = library_dir.join("exports");
        let cache_dir = root.join("cache");
        let backups_dir = root.join("backups");
        let logs_dir = root.join("logs");

        for dir in [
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
