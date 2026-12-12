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
