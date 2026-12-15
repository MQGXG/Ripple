use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::AppError;

/// 启动阶段用于定位资料库根目录的引导文件；数据库与缓存仍固定在应用数据目录。
pub const LIBRARY_ROOT_FILE: &str = "library-root.json";
pub const LIBRARY_CLEANUP_FILE: &str = "library-cleanup.json";
pub const SYSTEM_ROOT_FILE: &str = "system-root.json";
pub const SYSTEM_CLEANUP_FILE: &str = "system-cleanup.json";

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LibraryRootConfig {
    library_root: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SystemRootConfig {
    system_root: String,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LibraryCleanupQueue {
    target: String,
    paths: Vec<String>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SystemCleanupQueue {
    target: String,
    old_root: String,
}

pub fn read_library_root(app_data_dir: &Path) -> Option<PathBuf> {
    let raw = std::fs::read_to_string(app_data_dir.join(LIBRARY_ROOT_FILE)).ok()?;
    let config: LibraryRootConfig = match serde_json::from_str(&raw) {
        Ok(config) => config,
        Err(error) => {
            tracing::warn!(%error, "failed to parse library root config");
            return None;
        }
    };
    let trimmed = config.library_root.trim();

    if trimmed.is_empty() {
        return None;
    }

    let path = PathBuf::from(trimmed);

    if !path.is_absolute() {
        tracing::warn!(path = %trimmed, "library root config is not absolute");
        return None;
    }

    Some(std::path::absolute(&path).unwrap_or(path))
}

pub fn write_library_root(app_data_dir: &Path, library_root: &Path) -> Result<(), AppError> {
    if !library_root.is_absolute() {
        return Err(AppError::business(
            "STORAGE_LIBRARY_ROOT_INVALID",
            "资料库目录必须是绝对路径",
        ));
    }

    let config = LibraryRootConfig {
        library_root: library_root.to_string_lossy().into_owned(),
    };
    let value = serde_json::to_string_pretty(&config)?;
    write_json_atomic(&app_data_dir.join(LIBRARY_ROOT_FILE), &value)
}

pub fn read_system_root(app_data_dir: &Path) -> Option<PathBuf> {
    let raw = std::fs::read_to_string(app_data_dir.join(SYSTEM_ROOT_FILE)).ok()?;
    let config: SystemRootConfig = match serde_json::from_str(&raw) {
        Ok(config) => config,
        Err(error) => {
            tracing::warn!(%error, "failed to parse system root config");
            return None;
        }
    };
    let trimmed = config.system_root.trim();

    if trimmed.is_empty() {
        return None;
    }

    let path = PathBuf::from(trimmed);

    if !path.is_absolute() {
        tracing::warn!(path = %trimmed, "system root config is not absolute");
        return None;
    }

    Some(normalize(&path))
}

pub fn write_system_root(app_data_dir: &Path, system_root: &Path) -> Result<(), AppError> {
    if !system_root.is_absolute() {
        return Err(AppError::business(
            "STORAGE_SYSTEM_ROOT_INVALID",
            "系统数据目录必须是绝对路径",
        ));
    }

    let config = SystemRootConfig {
        system_root: system_root.to_string_lossy().into_owned(),
    };
    let value = serde_json::to_string_pretty(&config)?;
    write_json_atomic(&app_data_dir.join(SYSTEM_ROOT_FILE), &value)
}

/// 记录待清理的旧系统数据根；数据库、缓存、备份与日志将在下次启动后删除。
pub fn schedule_system_cleanup(
    app_data_dir: &Path,
    target: &Path,
    old_root: &Path,
) -> Result<(), AppError> {
    let target = normalize(target);
    let old_root = normalize(old_root);

    if target == old_root {
        return Ok(());
    }

    let queue = SystemCleanupQueue {
        target: target.to_string_lossy().into_owned(),
        old_root: old_root.to_string_lossy().into_owned(),
    };
    let value = serde_json::to_string_pretty(&queue)?;
    write_json_atomic(&app_data_dir.join(SYSTEM_CLEANUP_FILE), &value)
}

/// 在新系统数据根启动后清理旧目录；只删除 database / cache / backups / logs 四个子目录。
pub fn run_system_cleanup(app_data_dir: &Path, current_system_root: &Path) -> Result<(), AppError> {
    let marker = app_data_dir.join(SYSTEM_CLEANUP_FILE);
    let Ok(raw) = std::fs::read_to_string(&marker) else {
        return Ok(());
    };
    let queue: SystemCleanupQueue = match serde_json::from_str(&raw) {
        Ok(queue) => queue,
        Err(error) => {
            tracing::warn!(%error, "failed to parse system cleanup queue");
            let _ = std::fs::remove_file(&marker);
            return Ok(());
        }
    };
    let current = normalize(current_system_root);

    if queue.target != current.to_string_lossy() {
        return Ok(());
    }

    let old_root = normalize(Path::new(&queue.old_root));

    if !old_root.is_dir()
        || old_root == current
        || current.starts_with(&old_root)
        || (old_root != app_data_dir && app_data_dir.starts_with(&old_root))
    {
        let _ = std::fs::remove_file(&marker);
        return Ok(());
    }

    let mut failed = false;

    for name in ["database", "cache", "backups", "logs"] {
        let target = old_root.join(name);

        if target == current
            || target.starts_with(&current)
            || current.starts_with(&target)
            || target == app_data_dir
            || app_data_dir.starts_with(&target)
        {
            tracing::warn!(path = %target.display(), "skipping unsafe system cleanup path");
            continue;
        }

        if !target.exists() {
            continue;
        }

        if let Err(error) = remove_dir_all_with_retry(&target) {
            tracing::warn!(path = %target.display(), %error, "failed to remove old system data");
            failed = true;
        }
    }

    if !failed {
        let _ = std::fs::remove_file(&marker);
    }

    Ok(())
}

/// 记录待清理的旧资料库；真正的删除在下次启动、应用已经切换到新资料库之后执行。
pub fn schedule_library_cleanup(
    app_data_dir: &Path,
    target: &Path,
    old_library: &Path,
) -> Result<(), AppError> {
    let target = normalize(target);
    let old_library = normalize(old_library);

    if target == old_library {
        return Ok(());
    }

    let path = app_data_dir.join(LIBRARY_CLEANUP_FILE);
    let mut queue = std::fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<LibraryCleanupQueue>(&raw).ok())
        .unwrap_or_default();

    if queue.target != target.to_string_lossy() {
        queue = LibraryCleanupQueue {
            target: target.to_string_lossy().into_owned(),
            paths: Vec::new(),
        };
    }

    let old_text = old_library.to_string_lossy().into_owned();

    if !queue.paths.iter().any(|item| item == &old_text) {
        queue.paths.push(old_text);
    }

    let value = serde_json::to_string_pretty(&queue)?;
    write_json_atomic(&path, &value)
}

/// 在新资料库启动后清理旧资料库。只删除仍存在、且通过路径和结构校验的目录。
pub fn run_library_cleanup(app_data_dir: &Path, current_library: &Path) -> Result<(), AppError> {
    let marker = app_data_dir.join(LIBRARY_CLEANUP_FILE);
    let Ok(raw) = std::fs::read_to_string(&marker) else {
        return Ok(());
    };
    let mut queue: LibraryCleanupQueue = match serde_json::from_str(&raw) {
        Ok(queue) => queue,
        Err(error) => {
            tracing::warn!(%error, "failed to parse library cleanup queue");
            let _ = std::fs::remove_file(&marker);
            return Ok(());
        }
    };
    let current = normalize(current_library);

    if queue.target != current.to_string_lossy() {
        return Ok(());
    }

    let mut remaining = Vec::new();

    for value in queue.paths {
        let path = PathBuf::from(&value);

        if !is_safe_cleanup_path(app_data_dir, &current, &path) {
            tracing::warn!(path = %value, "skipping unsafe library cleanup path");
            continue;
        }

        match remove_dir_all_with_retry(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => {
                tracing::warn!(path = %value, %error, "failed to remove old library");
                remaining.push(value);
            }
        }
    }

    if remaining.is_empty() {
        let _ = std::fs::remove_file(&marker);
    } else {
        queue.paths = remaining;
        let value = serde_json::to_string_pretty(&queue)?;
        write_json_atomic(&marker, &value)?;
    }

    Ok(())
}

fn is_safe_cleanup_path(app_data_dir: &Path, current_library: &Path, path: &Path) -> bool {
    if !path.is_absolute() || !path.is_dir() {
        return false;
    }

    let app_data = normalize(app_data_dir);
    let current = normalize(current_library);
    let target = normalize(path);

    if target == current || target.starts_with(&current) || current.starts_with(&target) {
        return false;
    }

    if target == app_data || app_data.starts_with(&target) {
        return false;
    }

    for reserved in ["database", "cache", "backups", "logs"] {
        let dir = normalize(&app_data.join(reserved));

        if target == dir || target.starts_with(&dir) {
            return false;
        }
    }

    target.join("books").is_dir()
}

fn normalize(path: &Path) -> PathBuf {
    std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf())
}

/// Windows 上数据库连接池关闭后，WAL / 数据库文件句柄可能仍被延迟释放或被杀毒软件短暂占用；
/// 清理发生在启动阶段的后台线程中，短重试可避免偶发删除失败后必须等到下次启动。
fn remove_dir_all_with_retry(path: &Path) -> std::io::Result<()> {
    const ATTEMPTS: usize = 20;
    const DELAY_MS: u64 = 100;

    let mut last_error = None;

    for attempt in 0..ATTEMPTS {
        match std::fs::remove_dir_all(path) {
            Ok(()) => return Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(error) => {
                last_error = Some(error);

                if attempt + 1 < ATTEMPTS {
                    std::thread::sleep(std::time::Duration::from_millis(DELAY_MS));
                }
            }
        }
    }

    Err(last_error.unwrap_or_else(|| std::io::Error::other("remove directory failed")))
}

fn write_json_atomic(target: &Path, value: &str) -> Result<(), AppError> {
    let temp = target.with_extension("json.tmp");
    std::fs::write(&temp, value)?;

    if std::fs::rename(&temp, target).is_err() {
        if target.exists() {
            std::fs::remove_file(target)?;
        }
        std::fs::rename(&temp, target)?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    fn temp_dir() -> PathBuf {
        let dir = std::env::temp_dir().join(format!("ripple-location-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("dir");
        dir
    }

    #[test]
    fn writes_and_reads_absolute_library_root() {
        let dir = temp_dir();
        let library = dir.join("library");

        write_library_root(&dir, &library).expect("write");
        assert_eq!(read_library_root(&dir), Some(library));

        std::fs::write(dir.join(LIBRARY_ROOT_FILE), "{broken").expect("corrupt");
        assert_eq!(read_library_root(&dir), None);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rejects_relative_library_root() {
        let dir = temp_dir();
        let error = write_library_root(&dir, Path::new("library")).expect_err("relative");
        assert_eq!(error.code(), "STORAGE_LIBRARY_ROOT_INVALID");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn writes_and_reads_absolute_system_root() {
        let dir = temp_dir();
        let system = dir.join("system");

        write_system_root(&dir, &system).expect("write");
        assert_eq!(read_system_root(&dir), Some(system));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn cleans_up_old_system_dirs_without_touching_library() {
        let app_data = temp_dir();
        let old = app_data.join("old-system");
        let new = app_data.join("new-system");
        for name in ["database", "cache", "backups", "logs"] {
            std::fs::create_dir_all(old.join(name)).expect("old dir");
        }
        std::fs::create_dir_all(old.join("library")).expect("old library");
        std::fs::create_dir_all(new.join("database")).expect("new dir");

        schedule_system_cleanup(&app_data, &new, &old).expect("schedule");
        run_system_cleanup(&app_data, &new).expect("cleanup");

        assert!(!old.join("database").exists());
        assert!(!old.join("cache").exists());
        assert!(!old.join("backups").exists());
        assert!(!old.join("logs").exists());
        assert!(old.join("library").is_dir());
        assert!(!app_data.join(SYSTEM_CLEANUP_FILE).exists());

        let _ = std::fs::remove_dir_all(&app_data);
    }

    #[test]
    fn cleans_up_old_library_after_switch() {
        let app_data = temp_dir();
        let old = app_data.join("library");
        let new = app_data.join("relocated");
        std::fs::create_dir_all(old.join("books")).expect("old books");
        std::fs::create_dir_all(new.join("books")).expect("new books");
        std::fs::write(old.join("books/book.txt"), b"book").expect("book");

        schedule_library_cleanup(&app_data, &new, &old).expect("schedule");
        assert!(old.is_dir());
        assert!(app_data.join(LIBRARY_CLEANUP_FILE).is_file());

        run_library_cleanup(&app_data, &new).expect("cleanup");
        assert!(!old.exists());
        assert!(!app_data.join(LIBRARY_CLEANUP_FILE).exists());

        let _ = std::fs::remove_dir_all(&app_data);
    }

    #[test]
    fn refuses_to_cleanup_paths_without_library_structure() {
        let app_data = temp_dir();
        let new = app_data.join("relocated");
        let old = app_data.join("not-a-library");
        std::fs::create_dir_all(&new).expect("new");
        std::fs::create_dir_all(&old).expect("old");
        std::fs::write(old.join("keep.txt"), b"keep").expect("file");

        schedule_library_cleanup(&app_data, &new, &old).expect("schedule");
        run_library_cleanup(&app_data, &new).expect("cleanup");
        assert!(old.is_dir());

        let _ = std::fs::remove_dir_all(&app_data);
    }
}
