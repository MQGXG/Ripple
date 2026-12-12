use std::path::Path;

use crate::error::AppError;

/// 在系统文件管理器中打开目录；目录不存在时先创建。
pub fn open_directory(path: &Path) -> Result<(), AppError> {
    if !path.exists() {
        std::fs::create_dir_all(path)?;
    }

    spawn_explorer(path)
}

/// 在系统文件管理器中定位文件。
pub fn reveal_file(path: &Path) -> Result<(), AppError> {
    if !path.exists() {
        return Err(AppError::business(
            "SYSTEM_STORAGE_PATH_MISSING",
            "文件不存在或尚未创建",
        ));
    }

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        use std::process::Command;

        const CREATE_NO_WINDOW: u32 = 0x0800_0000;

        Command::new("explorer")
            .arg("/select,")
            .arg(path)
            .creation_flags(CREATE_NO_WINDOW)
            .spawn()?;

        Ok(())
    }

    #[cfg(not(windows))]
    {
        let _ = path;
        Err(unsupported())
    }
}

#[cfg(windows)]
fn spawn_explorer(path: &Path) -> Result<(), AppError> {
    use std::os::windows::process::CommandExt;
    use std::process::Command;

    const CREATE_NO_WINDOW: u32 = 0x0800_0000;

    Command::new("explorer")
        .arg(path)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()?;

    Ok(())
}

#[cfg(not(windows))]
fn spawn_explorer(path: &Path) -> Result<(), AppError> {
    let _ = path;
    Err(unsupported())
}

#[cfg(not(windows))]
fn unsupported() -> AppError {
    AppError::business(
        "SYSTEM_OPEN_UNSUPPORTED",
        "当前平台暂不支持打开系统文件管理器",
    )
}
