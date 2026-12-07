use std::collections::{HashMap, VecDeque};
use std::sync::Mutex;

use super::task::{TaskSnapshot, TaskStatus};

/// 单进程内保留的任务上限，超出时优先清理已结束任务。
const MAX_TASKS: usize = 200;

#[derive(Default)]
struct TaskState {
    tasks: HashMap<String, TaskSnapshot>,
    order: VecDeque<String>,
}

/// 内存任务注册表。V1 的任务在进程内生命周期，重启后清空。
#[derive(Default)]
pub struct TaskRegistry {
    state: Mutex<TaskState>,
}

impl TaskRegistry {
    pub fn insert(&self, snapshot: TaskSnapshot) {
        if let Ok(mut state) = self.state.lock() {
            if !state.tasks.contains_key(&snapshot.id) {
                state.order.push_back(snapshot.id.clone());
            }

            state.tasks.insert(snapshot.id.clone(), snapshot);
            prune(&mut state);
        }
    }

    pub fn update_progress(&self, id: &str, processed: u64, total: Option<u64>) {
        if let Ok(mut state) = self.state.lock() {
            if let Some(task) = state.tasks.get_mut(id) {
                task.status = TaskStatus::Running;
                task.processed = processed;
                task.total = total;
            }
        }
    }

    pub fn complete(&self, id: &str) {
        if let Ok(mut state) = self.state.lock() {
            if let Some(task) = state.tasks.get_mut(id) {
                task.status = TaskStatus::Completed;
                if let Some(total) = task.total {
                    task.processed = total;
                }
            }
        }
    }

    pub fn fail(&self, id: &str, message: impl Into<String>) {
        if let Ok(mut state) = self.state.lock() {
            if let Some(task) = state.tasks.get_mut(id) {
                task.status = TaskStatus::Failed;
                task.message = Some(message.into());
            }
        }
    }

    #[cfg(test)]
    pub fn snapshot(&self, id: &str) -> Option<TaskSnapshot> {
        self.state
            .lock()
            .ok()
            .and_then(|state| state.tasks.get(id).cloned())
    }

    pub fn list(&self) -> Vec<TaskSnapshot> {
        self.state
            .lock()
            .map(|state| {
                let mut list: Vec<_> = state.tasks.values().cloned().collect();
                list.sort_by(|a, b| a.id.cmp(&b.id));
                list
            })
            .unwrap_or_default()
    }
}

/// 超出上限时优先淘汰最早结束的任务；仍超限则淘汰最早插入的任务。
fn prune(state: &mut TaskState) {
    while state.tasks.len() > MAX_TASKS {
        let finished = state.order.iter().find(|id| {
            state
                .tasks
                .get(*id)
                .map(|task| {
                    matches!(
                        task.status,
                        TaskStatus::Completed | TaskStatus::Failed | TaskStatus::Cancelled
                    )
                })
                .unwrap_or(true)
        });

        let victim = finished.cloned().or_else(|| state.order.front().cloned());

        let Some(victim) = victim else {
            break;
        };

        state.tasks.remove(&victim);
        state.order.retain(|id| id != &victim);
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

    #[test]
    fn evicts_the_oldest_finished_task_when_over_limit() {
        let registry = TaskRegistry::default();

        for index in 0..MAX_TASKS {
            let id = format!("t{index}");
            registry.insert(TaskSnapshot::new(id.clone(), "book_import", Some(1)));
            registry.complete(&id);
        }

        registry.insert(TaskSnapshot::new("new", "book_import", Some(1)));

        assert!(registry.snapshot("t0").is_none());
        assert!(registry.snapshot("new").is_some());
        assert_eq!(registry.list().len(), MAX_TASKS);
    }

    #[test]
    fn keeps_running_tasks_when_evicting() {
        let registry = TaskRegistry::default();
        registry.insert(TaskSnapshot::new("running", "book_import", Some(1)));

        for index in 0..MAX_TASKS {
            let id = format!("t{index}");
            registry.insert(TaskSnapshot::new(id.clone(), "book_import", Some(1)));
            registry.complete(&id);
        }

        registry.insert(TaskSnapshot::new("new", "book_import", Some(1)));

        assert!(registry.snapshot("running").is_some());
        assert_eq!(registry.list().len(), MAX_TASKS);
    }
}
