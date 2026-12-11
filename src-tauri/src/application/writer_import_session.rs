//! 写作导入暂存会话：解析一次，按批读取章节预览。
//!
//! 会话数据存放在应用数据目录，不进入资料库备份。

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::RwLock;
use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::writer_import::{
    WriterImportAppendInput, WriterImportCommitChapter, WriterImportCommitInput,
    WriterImportPreview, WriterImportService,
};
use crate::error::AppError;
use crate::infrastructure::filesystem::layout::StorageLayout;

const MAX_READ_LIMIT: usize = 50;
const MAX_BATCH_BYTES: usize = 2 * 1024 * 1024;
const MAX_STAGE_CHAPTERS: usize = 50;
const MAX_STAGED_CHAPTERS: usize = 5_000;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportSessionSummary {
    pub session_id: String,
    pub title: String,
    pub author: Option<String>,
    pub description: Option<String>,
    pub format: String,
    pub total_chapters: usize,
    pub warnings: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportPreviewChapter {
    pub index: usize,
    pub title: String,
    pub text: String,
    pub volume_title: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct SessionMeta {
    session_id: String,
    title: String,
    author: Option<String>,
    description: Option<String>,
    format: String,
    total_chapters: usize,
    warnings: Vec<String>,
    source_path: String,
    target_work_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct PreviewChapterRecord {
    index: usize,
    title: String,
    text: String,
    volume_title: Option<String>,
}

struct Session {
    directory: PathBuf,
    offsets: Vec<u64>,
    target_work_id: Option<String>,
    source_path: String,
    staged_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StagedChapterRecord {
    title: String,
    content_json: Value,
    volume_title: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WriterImportFinishResult {
    pub work_id: String,
    pub chapters: usize,
    pub document_ids: Vec<String>,
    pub appended: bool,
}

pub struct ImportSessionStore {
    root: PathBuf,
    sessions: RwLock<HashMap<String, Session>>,
}

impl ImportSessionStore {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            sessions: RwLock::new(HashMap::new()),
        }
    }

    pub fn create(
        &self,
        preview: WriterImportPreview,
        source_path: &str,
        target_work_id: Option<String>,
    ) -> Result<WriterImportSessionSummary, AppError> {
        let session_id = Uuid::new_v4().to_string();
        let directory = self.root.join(&session_id);
        fs::create_dir_all(&directory)?;

        let mut offsets = Vec::with_capacity(preview.chapters.len());
        let mut file = File::create(directory.join("preview.jsonl"))?;
        let mut offset = 0u64;

        for (index, chapter) in preview.chapters.iter().enumerate() {
            let record = PreviewChapterRecord {
                index,
                title: chapter.title.clone(),
                text: chapter.text.clone(),
                volume_title: chapter.volume_title.clone(),
            };
            let line =
                serde_json::to_string(&record).map_err(|_| import_error("序列化导入章节失败"))?;
            let bytes = format!("{line}\n");
            file.write_all(bytes.as_bytes())?;
            offsets.push(offset);
            offset += bytes.len() as u64;
        }

        file.flush()?;

        let summary = WriterImportSessionSummary {
            session_id: session_id.clone(),
            title: preview.title,
            author: preview.author,
            description: preview.description,
            format: preview.format.as_str().to_string(),
            total_chapters: preview.chapters.len(),
            warnings: preview.warnings,
        };
        let meta = SessionMeta {
            session_id: session_id.clone(),
            title: summary.title.clone(),
            author: summary.author.clone(),
            description: summary.description.clone(),
            format: summary.format.clone(),
            total_chapters: summary.total_chapters,
            warnings: summary.warnings.clone(),
            source_path: source_path.to_string(),
            target_work_id: target_work_id.clone(),
        };
        fs::write(
            directory.join("meta.json"),
            serde_json::to_vec_pretty(&meta).map_err(|_| import_error("序列化导入会话失败"))?,
        )?;

        let session = Session {
            directory,
            offsets,
            target_work_id,
            source_path: source_path.to_string(),
            staged_count: 0,
        };

        self.sessions
            .write()
            .map_err(|_| import_error("导入会话锁失败"))?
            .insert(session_id, session);

        Ok(summary)
    }

    pub fn read_batch(
        &self,
        session_id: &str,
        offset: usize,
        limit: usize,
    ) -> Result<Vec<WriterImportPreviewChapter>, AppError> {
        let sessions = self
            .sessions
            .read()
            .map_err(|_| import_error("导入会话锁失败"))?;
        let session = sessions
            .get(session_id)
            .ok_or_else(|| import_error("导入会话不存在或已过期"))?;

        if offset >= session.offsets.len() {
            return Ok(Vec::new());
        }

        let limit = limit.clamp(1, MAX_READ_LIMIT);
        let end = (offset + limit).min(session.offsets.len());
        let mut file = File::open(session.directory.join("preview.jsonl"))?;
        let mut chapters = Vec::new();
        let mut total_bytes = 0usize;

        for file_offset in session.offsets.iter().take(end).skip(offset) {
            file.seek(SeekFrom::Start(*file_offset))?;
            let mut reader = BufReader::new(&file);
            let mut line = String::new();
            reader.read_line(&mut line)?;
            let record: PreviewChapterRecord = serde_json::from_str(line.trim_end())
                .map_err(|_| import_error("导入会话章节损坏"))?;

            if !chapters.is_empty() && total_bytes + record.text.len() > MAX_BATCH_BYTES {
                break;
            }

            total_bytes += record.text.len();
            chapters.push(WriterImportPreviewChapter {
                index: record.index,
                title: record.title,
                text: record.text,
                volume_title: record.volume_title,
            });
        }

        Ok(chapters)
    }

    pub fn stage_batch(
        &self,
        session_id: &str,
        chapters: Vec<WriterImportCommitChapter>,
    ) -> Result<usize, AppError> {
        if chapters.is_empty() {
            return Err(import_error("暂存批次为空"));
        }

        if chapters.len() > MAX_STAGE_CHAPTERS {
            return Err(import_error(format!(
                "单次暂存不能超过 {MAX_STAGE_CHAPTERS} 章"
            )));
        }

        let mut sessions = self
            .sessions
            .write()
            .map_err(|_| import_error("导入会话锁失败"))?;
        let session = sessions
            .get_mut(session_id)
            .ok_or_else(|| import_error("导入会话不存在或已过期"))?;

        if session.staged_count + chapters.len() > MAX_STAGED_CHAPTERS {
            return Err(import_error("导入章节数超过上限"));
        }

        let mut file = OpenOptions::new()
            .create(true)
            .append(true)
            .open(session.directory.join("staged.jsonl"))?;

        for chapter in chapters {
            if chapter.title.trim().is_empty() {
                return Err(import_error("暂存章节标题为空"));
            }

            let line = serde_json::to_string(&StagedChapterRecord {
                title: chapter.title,
                content_json: chapter.content_json,
                volume_title: chapter.volume_title,
            })
            .map_err(|_| import_error("序列化暂存章节失败"))?;
            file.write_all(line.as_bytes())?;
            file.write_all(b"\n")?;
            session.staged_count += 1;
        }

        file.flush()?;
        Ok(session.staged_count)
    }

    #[allow(clippy::too_many_arguments)]
    pub async fn finish(
        &self,
        pool: &SqlitePool,
        storage: &StorageLayout,
        session_id: &str,
        title: String,
        author: Option<String>,
        description: Option<String>,
        progress: Option<&(dyn Fn(usize, usize) + Sync)>,
    ) -> Result<WriterImportFinishResult, AppError> {
        let (directory, target_work_id, source_path, staged_count) = {
            let sessions = self
                .sessions
                .read()
                .map_err(|_| import_error("导入会话锁失败"))?;
            let session = sessions
                .get(session_id)
                .ok_or_else(|| import_error("导入会话不存在或已过期"))?;

            (
                session.directory.clone(),
                session.target_work_id.clone(),
                session.source_path.clone(),
                session.staged_count,
            )
        };

        if staged_count == 0 {
            return Err(import_error("没有已暂存的章节"));
        }

        let file = File::open(directory.join("staged.jsonl"))?;
        let mut chapters = Vec::with_capacity(staged_count);

        for line in BufReader::new(file).lines() {
            let line = line?;

            if line.trim().is_empty() {
                continue;
            }

            let record: StagedChapterRecord =
                serde_json::from_str(&line).map_err(|_| import_error("暂存章节内容损坏"))?;
            chapters.push(WriterImportCommitChapter {
                title: record.title,
                content_json: record.content_json,
                volume_title: record.volume_title,
            });
        }

        if chapters.len() != staged_count {
            return Err(import_error("暂存章节数量不一致"));
        }

        let service = WriterImportService::new(pool, storage);
        let result = if let Some(work_id) = target_work_id {
            let appended = service
                .append_with_progress(
                    WriterImportAppendInput {
                        work_id,
                        chapters,
                        source_path: Some(source_path),
                    },
                    progress,
                )
                .await?;
            WriterImportFinishResult {
                work_id: appended.work_id,
                chapters: appended.chapters,
                document_ids: appended.document_ids,
                appended: true,
            }
        } else {
            let committed = service
                .commit_with_progress(
                    WriterImportCommitInput {
                        title,
                        author,
                        description,
                        chapters,
                        source_path: Some(source_path),
                    },
                    progress,
                )
                .await?;
            WriterImportFinishResult {
                work_id: committed.work_id,
                chapters: committed.chapters,
                document_ids: Vec::new(),
                appended: false,
            }
        };

        self.cancel(session_id)?;
        Ok(result)
    }

    /// 启动时清理超过 TTL 的暂存会话目录。
    pub fn cleanup_stale(&self, max_age: Duration) {
        let Ok(entries) = fs::read_dir(&self.root) else {
            return;
        };
        let now = SystemTime::now();

        for entry in entries.flatten() {
            let path = entry.path();

            if !path.is_dir() {
                continue;
            }

            let modified = entry
                .metadata()
                .and_then(|metadata| metadata.modified())
                .unwrap_or(now);

            if now.duration_since(modified).unwrap_or_default() > max_age {
                remove_directory(&path);
            }
        }
    }

    pub fn cancel(&self, session_id: &str) -> Result<(), AppError> {
        let session = self
            .sessions
            .write()
            .map_err(|_| import_error("导入会话锁失败"))?
            .remove(session_id);

        let Some(session) = session else {
            return Ok(());
        };

        let _ = session.target_work_id;
        let _ = session.source_path;
        remove_directory(&session.directory);
        Ok(())
    }
}

fn remove_directory(path: &Path) {
    let _ = fs::remove_dir_all(path);
}

fn import_error(message: impl Into<String>) -> AppError {
    AppError::business("WRITER_IMPORT_FAILED", message)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::application::writer_import::{ImportTextFormat, WriterImportChapterPreview};

    fn preview(count: usize) -> WriterImportPreview {
        WriterImportPreview {
            title: "测试作品".to_string(),
            author: Some("作者".to_string()),
            description: None,
            format: ImportTextFormat::Markdown,
            chapters: (0..count)
                .map(|index| WriterImportChapterPreview {
                    title: format!("第{}章", index + 1),
                    text: format!("正文{index}"),
                    volume_title: (index == 0).then(|| "第一卷".to_string()),
                })
                .collect(),
            warnings: vec!["warning".to_string()],
        }
    }

    fn temp_root() -> PathBuf {
        std::env::temp_dir().join(format!("ripple-import-sessions-{}", Uuid::new_v4()))
    }

    #[test]
    fn reads_batches_in_order_and_cancels() {
        let root = temp_root();
        let store = ImportSessionStore::new(root.clone());
        let summary = store
            .create(preview(3), "C:/tmp/book.docx", Some("work-1".to_string()))
            .expect("create session");

        assert_eq!(summary.total_chapters, 3);
        assert_eq!(summary.format, "markdown");
        assert_eq!(summary.warnings, vec!["warning".to_string()]);

        let first = store
            .read_batch(&summary.session_id, 0, 2)
            .expect("read first");
        assert_eq!(first.len(), 2);
        assert_eq!(first[0].title, "第1章");
        assert_eq!(first[0].volume_title.as_deref(), Some("第一卷"));
        assert_eq!(first[1].text, "正文1");

        let second = store
            .read_batch(&summary.session_id, 2, 2)
            .expect("read second");
        assert_eq!(second.len(), 1);
        assert_eq!(second[0].title, "第3章");
        assert!(second[0].volume_title.is_none());

        let session_dir = root.join(&summary.session_id);
        assert!(session_dir.is_dir());
        store.cancel(&summary.session_id).expect("cancel");
        assert!(!session_dir.exists());
        assert!(store.read_batch(&summary.session_id, 0, 10).is_err());

        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn limits_batch_size() {
        let root = temp_root();
        let store = ImportSessionStore::new(root.clone());
        let summary = store
            .create(preview(3), "C:/tmp/book.docx", None)
            .expect("create session");

        let batch = store.read_batch(&summary.session_id, 0, 500).expect("read");
        assert_eq!(batch.len(), 3);

        let _ = std::fs::remove_dir_all(root);
    }
}
