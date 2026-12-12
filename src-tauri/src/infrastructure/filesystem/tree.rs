use std::path::Path;

use crate::error::AppError;

pub fn collect_stats(directory: &Path) -> Result<(usize, u64), AppError> {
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
            return Err(AppError::business(
                "STORAGE_TREE_SYMLINK",
                "目录包含符号链接，暂不支持迁移",
            ));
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

pub fn copy_contents(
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
            return Err(AppError::business(
                "STORAGE_TREE_SYMLINK",
                "目录包含符号链接，暂不支持迁移",
            ));
        }

        let destination = target.join(entry.file_name());

        if file_type.is_dir() {
            copy_contents(&entry.path(), &destination, files, bytes)?;
        } else if file_type.is_file() {
            std::fs::copy(entry.path(), &destination)?;
            *files += 1;
            *bytes = bytes.saturating_add(entry.metadata()?.len());
        }
    }

    Ok(())
}

pub fn clear_directory(directory: &Path) {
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
