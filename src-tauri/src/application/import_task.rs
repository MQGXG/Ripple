use std::path::Path;

use sqlx::SqlitePool;
use uuid::Uuid;

use crate::application::import::{BookImportService, ImportProgress};
use crate::application::tasks::registry::TaskRegistry;
use crate::application::tasks::task::TaskSnapshot;
use crate::domain::book::Book;
use crate::error::AppError;
use crate::infrastructure::filesystem::layout::StorageLayout;

pub const KIND_BOOK_IMPORT: &str = "book_import";

/// 任务生命周期的外部出口，用来把进度与结果转换为 Tauri 事件或测试替身。
pub trait TaskSink: Send + Sync {
    fn progress(&self, task_id: &str, progress: ImportProgress);
    fn complete(&self, task_id: &str);
    fn fail(&self, task_id: &str, error: &AppError);
}

/// 导入任务编排：创建任务、执行导入、更新任务状态。
///
/// command 只负责参数校验与 DTO 转换，任务生命周期不再散落在 IPC 层。
pub struct BookImportTaskService<'a> {
    pool: &'a SqlitePool,
    storage: &'a StorageLayout,
    tasks: &'a TaskRegistry,
}

impl<'a> BookImportTaskService<'a> {
    pub fn new(pool: &'a SqlitePool, storage: &'a StorageLayout, tasks: &'a TaskRegistry) -> Self {
        Self {
            pool,
            storage,
            tasks,
        }
    }

    pub async fn import(
        &self,
        source: &Path,
        sink: &(impl TaskSink + ?Sized),
    ) -> (String, Result<Book, AppError>) {
        let task_id = Uuid::new_v4().to_string();
        self.tasks.insert(TaskSnapshot::new(
            task_id.clone(),
            KIND_BOOK_IMPORT,
            Some(100),
        ));

        let reporter = |progress: ImportProgress| {
            self.tasks
                .update_progress(&task_id, progress.processed, progress.total);
            sink.progress(&task_id, progress);
        };

        let result = BookImportService::new(self.pool, self.storage)
            .import(source, &reporter)
            .await;

        match &result {
            Ok(_) => {
                self.tasks.complete(&task_id);
                sink.complete(&task_id);
            }
            Err(error) => {
                self.tasks.fail(&task_id, error.to_string());
                sink.fail(&task_id, error);
            }
        }

        (task_id, result)
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;
    use crate::application::tasks::task::TaskStatus;

    #[derive(Default)]
    struct RecordingSink {
        events: Mutex<Vec<&'static str>>,
    }

    impl TaskSink for RecordingSink {
        fn progress(&self, _: &str, _: ImportProgress) {
            self.events.lock().unwrap().push("progress");
        }

        fn complete(&self, _: &str) {
            self.events.lock().unwrap().push("complete");
        }

        fn fail(&self, _: &str, _: &AppError) {
            self.events.lock().unwrap().push("fail");
        }
    }

    fn temp_layout() -> StorageLayout {
        let root = std::env::temp_dir().join(format!("ripple-import-task-{}", Uuid::new_v4()));
        StorageLayout::create(&root).expect("layout")
    }

    async fn test_pool() -> SqlitePool {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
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

    #[tokio::test]
    async fn imports_text_and_reports_completion() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let source = layout.root.join("sample.txt");
        std::fs::write(&source, "第一章 开始\n\n正文内容。").expect("write");

        let tasks = TaskRegistry::default();
        let service = BookImportTaskService::new(&pool, &layout, &tasks);
        let sink = RecordingSink::default();

        let (task_id, result) = service.import(&source, &sink).await;
        result.expect("import");

        let snapshot = tasks.snapshot(&task_id).expect("snapshot");
        assert_eq!(snapshot.status, TaskStatus::Completed);

        let events = sink.events.lock().unwrap();
        assert!(events.contains(&"complete"));
        assert!(!events.contains(&"fail"));

        std::fs::remove_dir_all(&layout.root).ok();
    }

    #[tokio::test]
    async fn reports_failure_for_unsupported_format() {
        let layout = temp_layout();
        let pool = test_pool().await;
        let source = layout.root.join("sample.xyz");
        std::fs::write(&source, "content").expect("write");

        let tasks = TaskRegistry::default();
        let service = BookImportTaskService::new(&pool, &layout, &tasks);
        let sink = RecordingSink::default();

        let (task_id, result) = service.import(&source, &sink).await;
        let error = result.expect_err("unsupported format");
        assert_eq!(error.code(), "BOOK_UNSUPPORTED_FORMAT");

        let snapshot = tasks.snapshot(&task_id).expect("snapshot");
        assert_eq!(snapshot.status, TaskStatus::Failed);

        let events = sink.events.lock().unwrap();
        assert!(events.contains(&"fail"));
        assert!(!events.contains(&"complete"));

        std::fs::remove_dir_all(&layout.root).ok();
    }
}
