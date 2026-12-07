use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use chrono::Utc;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::domain::document::DocumentAsset;
use crate::error::AppError;
use crate::infrastructure::database::repositories::document_asset_repository::DocumentAssetRepository;
use crate::infrastructure::database::repositories::document_repository::DocumentRepository;
use crate::infrastructure::filesystem::layout::StorageLayout;
use crate::infrastructure::filesystem::storage::FileStorageService;

const MAX_ASSET_BYTES: u64 = 10 * 1024 * 1024;
const MAX_PATH_CHARS: usize = 4_096;

pub struct UploadDocumentAssetInput {
    pub document_id: String,
    pub source_path: String,
}

pub struct DocumentAssetService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
}

impl<'a> DocumentAssetService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout) -> Self {
        Self { pool, storage }
    }

    pub async fn upload(&self, input: UploadDocumentAssetInput) -> Result<DocumentAsset, AppError> {
        let document_id = normalize_id(&input.document_id)?;

        if DocumentRepository::new(self.pool)
            .get(&document_id)
            .await?
            .is_none()
        {
            return Err(document_not_found());
        }

        let (source, extension) = validate_image_path(&input.source_path)?;
        let hash = FileStorageService::hash_file(&source)?;
        let relative_path = format!("attachments/{hash}.{extension}");
        let target = self.storage.resolve_in_library(&relative_path)?;
        let repository = DocumentAssetRepository::new(self.pool);

        if let Some(existing) = repository
            .get_by_document_and_path(&document_id, &relative_path)
            .await?
        {
            return Ok(existing);
        }

        let copied = if target.is_file() {
            false
        } else {
            FileStorageService::new(self.storage.clone())
                .import_into_library(&source, &relative_path)
                .map_err(|_| invalid("复制图片失败"))?;
            true
        };

        let asset = DocumentAsset {
            id: Uuid::new_v4().to_string(),
            document_id,
            relative_path: relative_path.clone(),
            mime_type: Some(mime_type(extension).to_string()),
            created_at: Utc::now().to_rfc3339(),
        };

        let insert_result = {
            let mut conn = self.pool.acquire().await?;
            DocumentAssetRepository::create_in(&mut conn, &asset).await
        };

        if let Err(error) = insert_result {
            if copied {
                let storage = FileStorageService::new(self.storage.clone());
                let _ = storage
                    .remove_or_queue(self.pool, &target, "document_asset_insert_failed")
                    .await;
            }

            return Err(error);
        }

        Ok(asset)
    }
}

fn validate_image_path(path: &str) -> Result<(PathBuf, &'static str), AppError> {
    let trimmed = path.trim();

    if trimmed.is_empty() || trimmed.chars().count() > MAX_PATH_CHARS {
        return Err(invalid("图片路径为空或过长"));
    }

    let target = Path::new(trimmed);

    if !target.is_file() {
        return Err(invalid("图片文件不存在"));
    }

    let metadata = std::fs::metadata(target).map_err(|_| invalid("无法读取图片"))?;

    if metadata.len() == 0 {
        return Err(invalid("图片文件为空"));
    }

    if metadata.len() > MAX_ASSET_BYTES {
        return Err(invalid("图片不能超过 10 MB"));
    }

    let mut header = [0u8; 12];
    let mut file = File::open(target).map_err(|_| invalid("无法读取图片"))?;
    let read = file
        .read(&mut header)
        .map_err(|_| invalid("无法读取图片"))?;

    let extension = detect_image_format(&header[..read])
        .ok_or_else(|| invalid("只支持 PNG、JPG、WebP、GIF 图片"))?;

    Ok((target.to_path_buf(), extension))
}

fn detect_image_format(header: &[u8]) -> Option<&'static str> {
    if header.starts_with(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Some("png");
    }

    if header.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("jpg");
    }

    if header.len() >= 12 && &header[0..4] == b"RIFF" && &header[8..12] == b"WEBP" {
        return Some("webp");
    }

    if header.starts_with(b"GIF87a") || header.starts_with(b"GIF89a") {
        return Some("gif");
    }

    None
}

fn mime_type(extension: &str) -> &'static str {
    match extension {
        "jpg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        _ => "image/png",
    }
}

fn normalize_id(id: &str) -> Result<String, AppError> {
    let id = id.trim();

    if id.is_empty() || id.chars().count() > 64 {
        return Err(invalid("文档 ID 非法"));
    }

    Ok(id.to_string())
}

fn document_not_found() -> AppError {
    AppError::business("DOCUMENT_NOT_FOUND", "文档不存在或已删除")
}

fn invalid(message: impl Into<String>) -> AppError {
    AppError::business("DOCUMENT_ASSET_INVALID", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::documents::{CreateDocumentInput, DocumentService};
    use serde_json::json;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn test_pool() -> SqlitePool {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("memory database");

        sqlx::migrate!("./migrations")
            .run(&pool)
            .await
            .expect("migrations");

        pool
    }

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-assets-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    async fn seed_document(pool: &SqlitePool) -> String {
        DocumentService::new(pool)
            .create(CreateDocumentInput {
                work_id: None,
                title: Some("图片文档".to_string()),
                folder_id: None,
                content_json: Some(json!({ "type": "doc", "content": [] })),
            })
            .await
            .expect("document")
            .id
    }

    #[tokio::test]
    async fn uploads_deduplicates_and_rejects_invalid_images() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let document_id = seed_document(&pool).await;
        let service = DocumentAssetService::new(&pool, &layout);
        let source = layout.root.join("source.png");
        std::fs::write(
            &source,
            [0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0],
        )
        .expect("image");

        let first = service
            .upload(UploadDocumentAssetInput {
                document_id: document_id.clone(),
                source_path: source.to_string_lossy().into_owned(),
            })
            .await
            .expect("upload");
        assert!(first.relative_path.starts_with("attachments/"));
        assert_eq!(first.mime_type.as_deref(), Some("image/png"));
        assert!(layout
            .resolve_in_library(&first.relative_path)
            .expect("resolve")
            .is_file());

        let second = service
            .upload(UploadDocumentAssetInput {
                document_id: document_id.clone(),
                source_path: source.to_string_lossy().into_owned(),
            })
            .await
            .expect("dedupe");
        assert_eq!(first.id, second.id);
        assert_eq!(first.relative_path, second.relative_path);

        let invalid_source = layout.root.join("text.png");
        std::fs::write(&invalid_source, b"not an image").expect("text");
        let error = service
            .upload(UploadDocumentAssetInput {
                document_id,
                source_path: invalid_source.to_string_lossy().into_owned(),
            })
            .await
            .expect_err("invalid");
        assert_eq!(error.code(), "DOCUMENT_ASSET_INVALID");

        let _ = std::fs::remove_dir_all(&layout.root);
    }

    #[tokio::test]
    async fn rejects_missing_document() {
        let pool = test_pool().await;
        let layout = temp_layout();
        let service = DocumentAssetService::new(&pool, &layout);
        let source = layout.root.join("source.png");
        std::fs::write(&source, b"png").expect("file");

        let error = service
            .upload(UploadDocumentAssetInput {
                document_id: "missing".to_string(),
                source_path: source.to_string_lossy().into_owned(),
            })
            .await
            .expect_err("missing");
        assert_eq!(error.code(), "DOCUMENT_NOT_FOUND");

        let _ = std::fs::remove_dir_all(&layout.root);
    }
}
