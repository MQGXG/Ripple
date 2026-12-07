use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use uuid::Uuid;

use super::layout::StorageLayout;
use crate::domain::cleanup::PendingCleanup;
use crate::error::AppError;
use crate::infrastructure::database::repositories::pending_cleanup_repository::PendingCleanupRepository;

#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct ImportOutcome {
    pub relative_path: String,
    pub hash: String,
    pub size_bytes: u64,
}

/// 两阶段导入的中间状态：文件已复制到临时位置并完成校验，
/// 数据库事务成功后再 `commit_import` 原子重命名。
#[derive(Debug, Clone)]
pub struct StagedImport {
    pub relative_path: String,
    pub temp_path: PathBuf,
    pub final_path: PathBuf,
    pub hash: String,
    pub size_bytes: u64,
}

/// 文件存储服务：复制、哈希、原子重命名、失败清理。
/// M2 的书籍导入会接入；当前先建立边界与测试。
#[allow(dead_code)]
pub struct FileStorageService {
    layout: StorageLayout,
}

#[allow(dead_code)]
impl FileStorageService {
    pub fn new(layout: StorageLayout) -> Self {
        Self { layout }
    }

    pub fn layout(&self) -> &StorageLayout {
        &self.layout
    }

    /// 计算文件 SHA-256。
    pub fn hash_file(path: &Path) -> Result<String, AppError> {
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

    /// 复制到 library 内的临时文件并校验，返回待提交状态。
    pub fn stage_import(
        &self,
        source: &Path,
        relative_target: &str,
    ) -> Result<StagedImport, AppError> {
        let target = self.layout.resolve_in_library(relative_target)?;

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }

        let temp = target.with_extension(format!("{}.tmp", Uuid::new_v4()));

        if let Err(error) = fs::copy(source, &temp) {
            let _ = fs::remove_file(&temp);
            return Err(AppError::Io(error));
        }

        match Self::hash_file(&temp).and_then(|hash| {
            let size_bytes = fs::metadata(&temp)?.len();
            Ok((hash, size_bytes))
        }) {
            Ok((hash, size_bytes)) => Ok(StagedImport {
                relative_path: relative_target.to_string(),
                temp_path: temp,
                final_path: target,
                hash,
                size_bytes,
            }),
            Err(error) => {
                let _ = fs::remove_file(&temp);
                Err(error)
            }
        }
    }

    /// 计算字节内容的 SHA-256，供文本归一化后的去重使用。
    pub fn hash_bytes(bytes: &[u8]) -> String {
        let mut hasher = Sha256::new();
        hasher.update(bytes);
        hex::encode(hasher.finalize())
    }

    /// 把内存中的内容写入临时文件并校验，返回待提交状态。
    pub fn stage_bytes(
        &self,
        bytes: &[u8],
        relative_target: &str,
    ) -> Result<StagedImport, AppError> {
        let target = self.layout.resolve_in_library(relative_target)?;

        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent)?;
        }

        let temp = target.with_extension(format!("{}.tmp", Uuid::new_v4()));

        if let Err(error) = fs::write(&temp, bytes) {
            let _ = fs::remove_file(&temp);
            return Err(AppError::Io(error));
        }

        Ok(StagedImport {
            relative_path: relative_target.to_string(),
            temp_path: temp,
            final_path: target,
            hash: Self::hash_bytes(bytes),
            size_bytes: bytes.len() as u64,
        })
    }

    /// 把临时文件原子重命名到正式路径。
    pub fn commit_import(&self, staged: &StagedImport) -> Result<(), AppError> {
        fs::rename(&staged.temp_path, &staged.final_path)?;
        Ok(())
    }

    /// 放弃导入，清理临时文件。
    pub fn discard_import(&self, staged: &StagedImport) {
        let _ = fs::remove_file(&staged.temp_path);
    }

    /// 复制到 library 并立即提交，供不需要数据库编排的场景使用。
    pub fn import_into_library(
        &self,
        source: &Path,
        relative_target: &str,
    ) -> Result<ImportOutcome, AppError> {
        let staged = self.stage_import(source, relative_target)?;

        if let Err(error) = self.commit_import(&staged) {
            self.discard_import(&staged);
            return Err(error);
        }

        Ok(ImportOutcome {
            relative_path: staged.relative_path,
            hash: staged.hash,
            size_bytes: staged.size_bytes,
        })
    }

    /// 删除文件；失败时写入 pending_cleanup，交给后台重试。
    pub async fn remove_or_queue(
        &self,
        pool: &SqlitePool,
        path: &Path,
        reason: &str,
    ) -> Result<(), AppError> {
        match fs::remove_file(path) {
            Ok(()) => Ok(()),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(error) => {
                let relative = path
                    .strip_prefix(&self.layout.root)
                    .unwrap_or(path)
                    .to_string_lossy()
                    .into_owned();

                let item = PendingCleanup {
                    id: Uuid::new_v4().to_string(),
                    relative_path: relative,
                    reason: Some(reason.to_string()),
                    attempts: 0,
                    last_error: Some(error.to_string()),
                    created_at: chrono::Utc::now().to_rfc3339(),
                };
                PendingCleanupRepository::new(pool).enqueue(&item).await?;

                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-storage-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout should be created")
    }

    #[test]
    fn hash_is_stable() {
        let layout = temp_layout();
        let source = layout.root.join("sample.txt");
        std::fs::write(&source, b"ripple").expect("sample should be written");

        let first = FileStorageService::hash_file(&source).expect("hash");
        let second = FileStorageService::hash_file(&source).expect("hash");
        assert_eq!(first, second);

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn import_copies_file_into_library() {
        let layout = temp_layout();
        let source = layout.root.join("source.epub");
        std::fs::write(&source, b"epub-bytes").expect("source should be written");

        let service = FileStorageService::new(layout.clone());
        let outcome = service
            .import_into_library(&source, "books/source.epub")
            .expect("import");

        let target = layout.books_dir.join("source.epub");
        assert!(target.exists());
        assert_eq!(outcome.size_bytes, 10);
        assert_eq!(outcome.relative_path, "books/source.epub");

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[test]
    fn import_rejects_path_escape() {
        let layout = temp_layout();
        let source = layout.root.join("source.epub");
        std::fs::write(&source, b"epub-bytes").expect("source should be written");

        let service = FileStorageService::new(layout.clone());
        let result = service.import_into_library(&source, "../escape.epub");
        assert!(result.is_err());

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
