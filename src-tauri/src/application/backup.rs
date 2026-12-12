use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use chrono::Utc;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use uuid::Uuid;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::error::AppError;
use crate::infrastructure::database::repositories::backup_repository::BackupRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;

const BACKUP_FORMAT: &str = "ripple-backup";
const BACKUP_FORMAT_VERSION: u32 = 1;
const RESTORE_FORMAT: &str = "ripple-restore";
const RESTORE_FORMAT_VERSION: u32 = 1;
const MANIFEST_NAME: &str = "manifest.json";
const PENDING_RESTORE_NAME: &str = "pending-restore.json";
const DATABASE_ENTRY: &str = "database/app.sqlite";
const LIBRARY_ENTRY: &str = "library";
const MAX_MANIFEST_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupFileEntry {
    pub path: String,
    pub size: u64,
    pub sha256: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupManifest {
    pub format: String,
    pub format_version: u32,
    pub app_version: String,
    pub schema_version: String,
    pub created_at: String,
    pub files: Vec<BackupFileEntry>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupSummary {
    pub path: String,
    pub bytes: u64,
    pub files: usize,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackupInspection {
    pub app_version: String,
    pub schema_version: String,
    pub created_at: String,
    pub files: usize,
    pub bytes: u64,
    pub format_version: u32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RestorePreparation {
    pub requires_restart: bool,
    pub files: usize,
    pub bytes: u64,
    pub created_at: String,
}

#[derive(Debug, Clone)]
pub struct RestoreApplied {
    pub backup_path: String,
    pub safety_dir: String,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PendingRestore {
    format: String,
    format_version: u32,
    staging_dir: String,
    backup_path: String,
    created_at: String,
    app_version: String,
    schema_version: String,
}

pub struct BackupService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> BackupService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    pub async fn create_backup(&self, target: &Path) -> Result<BackupSummary, AppError> {
        validate_target(target, self.storage)?;
        let now = Utc::now().to_rfc3339();
        let schema_version = self
            .schema_version()
            .await
            .unwrap_or_else(|_| "unknown".to_string());
        let staging = self
            .storage
            .cache_dir
            .join(format!("backup-{}", Uuid::new_v4()));

        let result = self
            .build_backup(target, &staging, &schema_version, &now)
            .await;
        let _ = fs::remove_dir_all(&staging);
        result
    }

    /// 生成自动备份到指定目录，并按保留份数轮转 `ripple-auto-*.zip`。
    pub async fn create_auto_backup(
        &self,
        directory: &Path,
        retention: u32,
    ) -> Result<BackupSummary, AppError> {
        validate_backup_directory(directory, self.storage)?;

        let target = directory.join(format!(
            "ripple-auto-{}-{}.zip",
            Utc::now().format("%Y%m%d-%H%M%S-%3f"),
            &Uuid::new_v4().to_string()[..8]
        ));
        let summary = self.create_backup(&target).await?;
        prune_auto_backups(directory, retention)?;
        Ok(summary)
    }

    async fn build_backup(
        &self,
        target: &Path,
        staging: &Path,
        schema_version: &str,
        created_at: &str,
    ) -> Result<BackupSummary, AppError> {
        fs::create_dir_all(staging.join("database"))?;
        fs::create_dir_all(staging.join(LIBRARY_ENTRY))?;

        let snapshot = staging.join(DATABASE_ENTRY);
        self.snapshot_database(&snapshot).await?;

        let mut files = Vec::new();
        add_manifest_file(&mut files, &snapshot, DATABASE_ENTRY)?;

        let mut library_files = Vec::new();
        collect_files_skipping(
            &self.storage.library_dir,
            &self.storage.library_dir,
            &mut library_files,
            &["fonts"],
        )?;

        for (relative, source) in &library_files {
            let target = staging.join(LIBRARY_ENTRY).join(relative);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(source, &target)?;
            add_manifest_file(&mut files, &target, &format!("{LIBRARY_ENTRY}/{relative}"))?;
        }

        let manifest = BackupManifest {
            format: BACKUP_FORMAT.to_string(),
            format_version: BACKUP_FORMAT_VERSION,
            app_version: env!("CARGO_PKG_VERSION").to_string(),
            schema_version: schema_version.to_string(),
            created_at: created_at.to_string(),
            files,
        };
        let manifest_path = staging.join(MANIFEST_NAME);
        fs::write(&manifest_path, serde_json::to_vec_pretty(&manifest)?)?;

        let temporary = self
            .storage
            .cache_dir
            .join(format!("backup-{}.zip", Uuid::new_v4()));
        zip_staging(staging, &temporary)?;

        if target.exists() {
            fs::remove_file(target)?;
        }
        fs::rename(&temporary, target)?;
        let bytes = fs::metadata(target)?.len();

        Ok(BackupSummary {
            path: target.to_string_lossy().into_owned(),
            bytes,
            files: manifest.files.len(),
            created_at: created_at.to_string(),
        })
    }

    async fn snapshot_database(&self, target: &Path) -> Result<(), AppError> {
        if target.exists() {
            fs::remove_file(target)?;
        }

        BackupRepository::new(self.pool)
            .snapshot_into(target)
            .await
            .map_err(|error| backup_error(format!("数据库快照失败：{error}")))?;

        if !target.is_file() {
            return Err(backup_error("数据库快照没有生成"));
        }

        Ok(())
    }

    async fn schema_version(&self) -> Result<String, AppError> {
        Ok(BackupRepository::new(self.pool)
            .schema_version()
            .await?
            .unwrap_or_else(|| "unknown".to_string()))
    }

    pub fn inspect(&self, path: &Path) -> Result<BackupInspection, AppError> {
        let file = File::open(path)?;
        let mut archive = ZipArchive::new(file).map_err(zip_error)?;
        let manifest = read_manifest(&mut archive)?;
        let bytes = fs::metadata(path)?.len();

        Ok(BackupInspection {
            app_version: manifest.app_version,
            schema_version: manifest.schema_version,
            created_at: manifest.created_at,
            files: manifest.files.len(),
            bytes,
            format_version: manifest.format_version,
        })
    }

    pub fn prepare_restore(&self, path: &Path) -> Result<RestorePreparation, AppError> {
        let pending_path = self.storage.root.join(PENDING_RESTORE_NAME);

        if pending_path.exists() {
            return Err(backup_error("已有待恢复备份，请先重启应用"));
        }

        let staging = self
            .storage
            .cache_dir
            .join(format!("restore-{}", Uuid::new_v4()));
        fs::create_dir_all(&staging)?;

        let result = (|| {
            let file = File::open(path)?;
            let mut archive = ZipArchive::new(file).map_err(zip_error)?;
            let manifest = read_manifest(&mut archive)?;
            extract_verified(&mut archive, &staging, &manifest)?;

            let pending = PendingRestore {
                format: RESTORE_FORMAT.to_string(),
                format_version: RESTORE_FORMAT_VERSION,
                staging_dir: staging.to_string_lossy().into_owned(),
                backup_path: path.to_string_lossy().into_owned(),
                created_at: manifest.created_at.clone(),
                app_version: manifest.app_version.clone(),
                schema_version: manifest.schema_version.clone(),
            };
            fs::write(&pending_path, serde_json::to_vec_pretty(&pending)?)?;

            Ok(RestorePreparation {
                requires_restart: true,
                files: manifest.files.len(),
                bytes: fs::metadata(path)?.len(),
                created_at: manifest.created_at,
            })
        })();

        if result.is_err() {
            let _ = fs::remove_dir_all(&staging);
        }

        result
    }
}

/// 启动时在打开数据库池之前应用待恢复包。
pub fn apply_pending_restore(storage: &StorageLayout) -> Result<Option<RestoreApplied>, AppError> {
    let pending_path = storage.root.join(PENDING_RESTORE_NAME);

    if !pending_path.is_file() {
        return Ok(None);
    }

    let pending: PendingRestore = match fs::read_to_string(&pending_path)
        .ok()
        .and_then(|text| serde_json::from_str::<PendingRestore>(&text).ok())
    {
        Some(pending)
            if pending.format == RESTORE_FORMAT
                && pending.format_version <= RESTORE_FORMAT_VERSION =>
        {
            pending
        }
        _ => {
            let _ = fs::remove_file(&pending_path);
            return Err(backup_error("待恢复描述文件无效，已跳过"));
        }
    };

    let staging = PathBuf::from(&pending.staging_dir);

    if !staging.starts_with(&storage.cache_dir) || !staging.is_dir() {
        let _ = fs::remove_file(&pending_path);
        return Err(backup_error("待恢复暂存目录无效，已跳过"));
    }

    let manifest = match read_manifest_from_directory(&staging) {
        Ok(manifest) => manifest,
        Err(error) => {
            let _ = fs::remove_file(&pending_path);
            return Err(error);
        }
    };

    if let Err(error) = verify_directory(&staging, &manifest) {
        let _ = fs::remove_file(&pending_path);
        return Err(error);
    }

    let safety = storage.backups_dir.join(format!(
        "restore-safety-{}",
        Utc::now().format("%Y%m%d-%H%M%S")
    ));
    fs::create_dir_all(&safety)?;

    let database_backup = safety.join("database");
    let library_backup = safety.join("library");
    let mut moved_database = false;
    let mut moved_library = false;

    let result = (|| {
        if storage.database_dir.exists() {
            rename_with_retry(&storage.database_dir, &database_backup)
                .map_err(|error| backup_error(format!("移动当前数据库失败：{error}")))?;
            moved_database = true;
        }
        if storage.library_dir.exists() {
            rename_with_retry(&storage.library_dir, &library_backup)
                .map_err(|error| backup_error(format!("移动当前资料库失败：{error}")))?;
            moved_library = true;
        }

        fs::create_dir_all(&storage.database_dir)?;
        fs::create_dir_all(&storage.library_dir)?;

        let snapshot = staging.join(DATABASE_ENTRY);

        if !snapshot.is_file() {
            return Err(backup_error("备份缺少数据库快照"));
        }

        fs::copy(&snapshot, storage.database_dir.join("app.sqlite"))?;
        copy_directory(&staging.join(LIBRARY_ENTRY), &storage.library_dir)?;

        // 字体不进入备份（见 collect_files_skipping 的调用处），但恢复时不能把本机
        // 已导入的字体一并丢掉：把恢复前移到安全目录的字体复制回资料库。
        if moved_library {
            copy_directory(
                &library_backup.join("fonts"),
                &storage.library_dir.join("fonts"),
            )?;
        }

        fs::remove_file(&pending_path)?;
        let _ = fs::remove_dir_all(&staging);

        Ok(RestoreApplied {
            backup_path: pending.backup_path.clone(),
            safety_dir: safety.to_string_lossy().into_owned(),
        })
    })();

    if result.is_err() {
        let _ = fs::remove_dir_all(&storage.database_dir);
        let _ = fs::remove_dir_all(&storage.library_dir);

        if moved_database {
            let _ = fs::rename(&database_backup, &storage.database_dir);
        }
        if moved_library {
            let _ = fs::rename(&library_backup, &storage.library_dir);
        }

        let _ = fs::remove_file(&pending_path);
    }

    result.map(Some)
}

fn validate_backup_directory(directory: &Path, storage: &StorageLayout) -> Result<(), AppError> {
    if !directory.is_absolute() || !directory.is_dir() {
        return Err(backup_error("备份目录不存在"));
    }

    if directory.starts_with(&storage.library_dir)
        || directory.starts_with(&storage.database_dir)
        || directory.starts_with(&storage.cache_dir)
    {
        return Err(backup_error("备份目录不能位于资料库或缓存目录内"));
    }

    Ok(())
}

fn prune_auto_backups(directory: &Path, retention: u32) -> Result<(), AppError> {
    let retention = retention.clamp(1, 100) as usize;
    let mut files = Vec::new();

    for entry in fs::read_dir(directory)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_string();

        if entry.file_type()?.is_file()
            && name.starts_with("ripple-auto-")
            && name.ends_with(".zip")
        {
            files.push((name, entry.path()));
        }
    }

    files.sort_by(|a, b| a.0.cmp(&b.0));

    let remove_count = files.len().saturating_sub(retention);

    for (_, path) in files.into_iter().take(remove_count) {
        fs::remove_file(path)?;
    }

    Ok(())
}

fn validate_target(target: &Path, storage: &StorageLayout) -> Result<(), AppError> {
    if target.extension().and_then(|value| value.to_str()) != Some("zip") {
        return Err(backup_error("备份文件必须使用 .zip 扩展名"));
    }

    if !target.is_absolute() {
        return Err(backup_error("备份路径必须是绝对路径"));
    }

    if target.starts_with(&storage.library_dir)
        || target.starts_with(&storage.database_dir)
        || target.starts_with(&storage.cache_dir)
    {
        return Err(backup_error("备份文件不能写入资料库或缓存目录"));
    }

    let parent = target
        .parent()
        .filter(|parent| parent.is_dir())
        .ok_or_else(|| backup_error("备份目录不存在"))?;

    if !parent.is_dir() {
        return Err(backup_error("备份目录不存在"));
    }

    Ok(())
}

fn collect_files(
    root: &Path,
    directory: &Path,
    output: &mut Vec<(String, PathBuf)>,
) -> Result<(), AppError> {
    collect_files_skipping(root, directory, output, &[])
}

/// 收集资料库文件，但跳过指定的一级目录。
///
/// 备份时用 `fonts` 跳过用户导入的本地字体：字体是可重新导入的本机资源，
/// 不进入备份，避免无限导入后备份体积持续膨胀。
fn collect_files_skipping(
    root: &Path,
    directory: &Path,
    output: &mut Vec<(String, PathBuf)>,
    skip_top: &[&str],
) -> Result<(), AppError> {
    if !directory.is_dir() {
        return Ok(());
    }

    let mut entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let file_type = entry.file_type()?;

        if file_type.is_symlink() {
            continue;
        }

        let path = entry.path();

        if file_type.is_dir() {
            if directory == root
                && skip_top
                    .iter()
                    .any(|name| entry.file_name().to_string_lossy() == *name)
            {
                continue;
            }

            collect_files_skipping(root, &path, output, skip_top)?;
        } else if file_type.is_file() {
            let relative = path
                .strip_prefix(root)
                .map_err(|_| backup_error("资料库路径不在资料库目录内"))?
                .to_string_lossy()
                .replace('\\', "/");
            output.push((relative, path));
        }
    }

    Ok(())
}

fn add_manifest_file(
    files: &mut Vec<BackupFileEntry>,
    path: &Path,
    relative: &str,
) -> Result<(), AppError> {
    let size = fs::metadata(path)?.len();
    files.push(BackupFileEntry {
        path: relative.to_string(),
        size,
        sha256: hash_file(path)?,
    });
    Ok(())
}

fn hash_file(path: &Path) -> Result<String, AppError> {
    let mut file = File::open(path)?;
    let mut hasher = Sha256::new();
    let mut buffer = [0u8; 64 * 1024];

    loop {
        let read = file.read(&mut buffer)?;

        if read == 0 {
            break;
        }

        hasher.update(&buffer[..read]);
    }

    Ok(hex::encode(hasher.finalize()))
}

fn zip_staging(staging: &Path, target: &Path) -> Result<(), AppError> {
    let file = File::create(target)?;
    let mut writer = ZipWriter::new(file);
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

    let manifest = staging.join(MANIFEST_NAME);
    writer
        .start_file(MANIFEST_NAME, options)
        .map_err(zip_error)?;
    std::io::copy(&mut File::open(manifest)?, &mut writer)?;

    let mut files = Vec::new();
    collect_files(staging, &staging.join("database"), &mut files)?;
    collect_files(staging, &staging.join(LIBRARY_ENTRY), &mut files)?;

    for (relative, path) in files {
        writer.start_file(relative, options).map_err(zip_error)?;
        std::io::copy(&mut File::open(path)?, &mut writer)?;
    }

    writer.finish().map_err(zip_error)?;
    Ok(())
}

fn read_manifest(archive: &mut ZipArchive<File>) -> Result<BackupManifest, AppError> {
    let mut entry = archive
        .by_name(MANIFEST_NAME)
        .map_err(|_| backup_error("备份缺少 manifest.json"))?;

    if entry.size() > MAX_MANIFEST_BYTES {
        return Err(backup_error("manifest.json 超过大小限制"));
    }

    let mut text = String::new();
    entry.read_to_string(&mut text)?;
    parse_manifest(&text)
}

fn read_manifest_from_directory(staging: &Path) -> Result<BackupManifest, AppError> {
    let path = staging.join(MANIFEST_NAME);
    let metadata = fs::metadata(&path)?;

    if metadata.len() > MAX_MANIFEST_BYTES {
        return Err(backup_error("manifest.json 超过大小限制"));
    }

    parse_manifest(&fs::read_to_string(path)?)
}

fn parse_manifest(text: &str) -> Result<BackupManifest, AppError> {
    let manifest: BackupManifest =
        serde_json::from_str(text).map_err(|_| backup_error("备份清单不是有效 JSON"))?;

    if manifest.format != BACKUP_FORMAT || manifest.format_version > BACKUP_FORMAT_VERSION {
        return Err(backup_error("备份格式或版本不受支持"));
    }

    if manifest.files.is_empty() {
        return Err(backup_error("备份清单没有文件"));
    }

    Ok(manifest)
}

fn extract_verified(
    archive: &mut ZipArchive<File>,
    staging: &Path,
    manifest: &BackupManifest,
) -> Result<(), AppError> {
    for entry in &manifest.files {
        let relative = safe_relative_path(&entry.path)?;
        let mut source = archive
            .by_name(&entry.path)
            .map_err(|_| backup_error(format!("备份缺少文件：{}", entry.path)))?;

        if source.is_dir() || source.size() != entry.size {
            return Err(backup_error(format!("备份文件大小不一致：{}", entry.path)));
        }

        let target = staging.join(&relative);

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }

        let mut output = File::create(&target)?;
        let mut hasher = Sha256::new();
        let mut total = 0u64;
        let mut buffer = [0u8; 64 * 1024];

        loop {
            let read = source.read(&mut buffer)?;

            if read == 0 {
                break;
            }

            total += read as u64;
            hasher.update(&buffer[..read]);
            output.write_all(&buffer[..read])?;
        }

        if total != entry.size {
            return Err(backup_error(format!("备份文件读取不完整：{}", entry.path)));
        }

        let digest = hex::encode(hasher.finalize());

        if !digest.eq_ignore_ascii_case(&entry.sha256) {
            return Err(backup_error(format!("备份文件校验失败：{}", entry.path)));
        }
    }

    fs::write(
        staging.join(MANIFEST_NAME),
        serde_json::to_vec_pretty(manifest)?,
    )?;
    Ok(())
}

fn verify_directory(staging: &Path, manifest: &BackupManifest) -> Result<(), AppError> {
    for entry in &manifest.files {
        let relative = safe_relative_path(&entry.path)?;
        let path = staging.join(relative);

        if !path.is_file() {
            return Err(backup_error(format!("暂存文件缺失：{}", entry.path)));
        }

        let size = fs::metadata(&path)?.len();

        if size != entry.size || !hash_file(&path)?.eq_ignore_ascii_case(&entry.sha256) {
            return Err(backup_error(format!("暂存文件校验失败：{}", entry.path)));
        }
    }

    Ok(())
}

fn safe_relative_path(value: &str) -> Result<PathBuf, AppError> {
    let normalized = value.replace('\\', "/");
    let path = Path::new(&normalized);

    if path.is_absolute() || path.as_os_str().is_empty() {
        return Err(backup_error("备份文件路径非法"));
    }

    let mut result = PathBuf::new();

    for component in path.components() {
        match component {
            Component::Normal(part) if part != "." => result.push(part),
            Component::CurDir => {}
            _ => return Err(backup_error("备份文件路径包含越界片段")),
        }
    }

    if result.as_os_str().is_empty() {
        return Err(backup_error("备份文件路径为空"));
    }

    Ok(result)
}

fn rename_with_retry(source: &Path, target: &Path) -> std::io::Result<()> {
    // Windows 上数据库 / 资料库目录可能仍被连接池、索引服务或杀毒软件短暂占用。
    // 恢复发生在应用启动阶段，给文件句柄留出足够的释放时间，避免偶发 os error 5。
    const ATTEMPTS: usize = 40;
    const DELAY_MS: u64 = 100;

    let mut last_error = None;

    for attempt in 0..ATTEMPTS {
        match fs::rename(source, target) {
            Ok(()) => return Ok(()),
            Err(error) => {
                last_error = Some(error);

                if attempt + 1 < ATTEMPTS {
                    std::thread::sleep(std::time::Duration::from_millis(DELAY_MS));
                }
            }
        }
    }

    Err(last_error.unwrap_or_else(|| std::io::Error::other("rename failed")))
}

fn copy_directory(source: &Path, target: &Path) -> Result<(), AppError> {
    if !source.is_dir() {
        return Ok(());
    }

    fs::create_dir_all(target)?;

    let mut entries = fs::read_dir(source)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let file_type = entry.file_type()?;

        if file_type.is_symlink() {
            continue;
        }

        let path = entry.path();
        let destination = target.join(entry.file_name());

        if file_type.is_dir() {
            copy_directory(&path, &destination)?;
        } else if file_type.is_file() {
            fs::copy(path, destination)?;
        }
    }

    Ok(())
}

fn zip_error(error: zip::result::ZipError) -> AppError {
    backup_error(format!("备份压缩包处理失败：{error}"))
}

fn backup_error(message: impl Into<String>) -> AppError {
    AppError::business("BACKUP_FAILED", message)
}

#[cfg(test)]
#[path = "backup_tests.rs"]
mod tests;
