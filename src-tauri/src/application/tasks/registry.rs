use std::collections::HashMap;
use std::sync::Mutex;

use super::task::{TaskSnapshot, TaskStatus};

/// 内存任务注册表。V1 的任务在进程内生命周期，重启后清空。
#[derive(Default)]
pub struct TaskRegistry {
    tasks: Mutex<HashMap<String, TaskSnapshot>>,
}

#[allow(dead_code)]
impl TaskRegistry {
    pub fn insert(&self, snapshot: TaskSnapshot) {
        if let Ok(mut tasks) = self.tasks.lock() {
            tasks.insert(snapshot.id.clone(), snapshot);
        }
    }

    pub fn update_progress(&self, id: &str, processed: u64, total: Option<u64>) {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(id) {
                task.status = TaskStatus::Running;
                task.processed = processed;
                task.total = total;
            }
        }
    }

    pub fn complete(&self, id: &str) {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(id) {
                task.status = TaskStatus::Completed;
                if let Some(total) = task.total {
                    task.processed = total;
                }
            }
        }
    }

    pub fn fail(&self, id: &str, message: impl Into<String>) {
        if let Ok(mut tasks) = self.tasks.lock() {
            if let Some(task) = tasks.get_mut(id) {
                task.status = TaskStatus::Failed;
                task.message = Some(message.into());
            }
        }
    }

    pub fn snapshot(&self, id: &str) -> Option<TaskSnapshot> {
        self.tasks
            .lock()
            .ok()
            .and_then(|tasks| tasks.get(id).cloned())
    }

    pub fn list(&self) -> Vec<TaskSnapshot> {
        self.tasks
            .lock()
            .map(|tasks| {
                let mut list: Vec<_> = tasks.values().cloned().collect();
                list.sort_by(|a, b| a.id.cmp(&b.id));
                list
            })
            .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracks_task_lifecycle() {
        let registry = TaskRegistry::default();
        registry.insert(TaskSnapshot::new("t1", "book_import", Some(10)));

        registry.update_progress("t1", 4, Some(10));
        let snapshot = registry.snapshot("t1").expect("task");
        assert_eq!(snapshot.status, TaskStatus::Running);
        assert_eq!(snapshot.processed, 4);

        registry.complete("t1");
        let snapshot = registry.snapshot("t1").expect("task");
        assert_eq!(snapshot.status, TaskStatus::Completed);
        assert_eq!(snapshot.processed, 10);
    }
}
