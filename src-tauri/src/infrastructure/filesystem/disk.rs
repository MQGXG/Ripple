//! 磁盘空间与磁盘错误判断。
//!
//! 字体导入不再设置固定大小上限，改为在复制前按资料库所在磁盘的可用空间检查；
//! Windows 使用 `GetDiskFreeSpaceExW`，其他平台返回 `None` 时跳过预检查，
//! 由复制错误兜底。

use std::path::Path;

/// 返回目标路径所在磁盘对当前用户可用的字节数。
///
/// 路径无法解析或平台不支持时返回 `None`，调用方应继续执行并依赖写入错误兜底。
#[cfg(windows)]
pub fn available_bytes(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetDiskFreeSpaceExW(
            directory: *const u16,
            free_bytes_available: *mut u64,
            total_bytes: *mut u64,
            total_free_bytes: *mut u64,
        ) -> i32;
    }

    let mut wide: Vec<u16> = path.as_os_str().encode_wide().collect();
    wide.push(0);

    let mut available = 0u64;
    let mut total = 0u64;
    let mut total_free = 0u64;

    let ok = unsafe {
        // SAFETY: `wide` is a NUL-terminated UTF-16 buffer, and all out-pointers
        // point to valid, properly aligned `u64` locals.
        GetDiskFreeSpaceExW(wide.as_ptr(), &mut available, &mut total, &mut total_free)
    };

    (ok != 0).then_some(available)
}

#[cfg(not(windows))]
pub fn available_bytes(_path: &Path) -> Option<u64> {
    None
}

/// 统计目录下所有普通文件的字节数；读取失败的条目跳过，不阻断设置页。
pub fn directory_size_bytes(path: &Path) -> u64 {
    fn walk(path: &Path, total: &mut u64) {
        let Ok(entries) = std::fs::read_dir(path) else {
            return;
        };

        for entry in entries.flatten() {
            let Ok(file_type) = entry.file_type() else {
                continue;
            };

            if file_type.is_symlink() {
                continue;
            }

            if file_type.is_dir() {
                walk(&entry.path(), total);
            } else if let Ok(metadata) = entry.metadata() {
                *total = total.saturating_add(metadata.len());
            }
        }
    }

    let mut total = 0;
    walk(path, &mut total);
    total
}

/// 判断 IO 错误是否为磁盘空间不足。
pub(crate) fn is_disk_full(error: &std::io::Error) -> bool {
    #[cfg(windows)]
    {
        // ERROR_HANDLE_DISK_FULL / ERROR_DISK_FULL
        matches!(error.raw_os_error(), Some(39) | Some(112))
    }
    #[cfg(not(windows))]
    {
        // ENOSPC
        error.raw_os_error() == Some(28)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use uuid::Uuid;

    #[test]
    fn sums_nested_file_sizes() {
        let root = std::env::temp_dir().join(format!("ripple-disk-size-{}", Uuid::new_v4()));
        let nested = root.join("library").join("books");
        std::fs::create_dir_all(&nested).expect("dirs");
        std::fs::write(root.join("root.txt"), b"1234").expect("root file");
        std::fs::write(nested.join("book.epub"), b"123456").expect("nested file");

        assert_eq!(directory_size_bytes(&root), 10);
        assert_eq!(directory_size_bytes(&nested), 6);
        assert_eq!(directory_size_bytes(&root.join("missing")), 0);

        let _ = std::fs::remove_dir_all(&root);
    }
}
