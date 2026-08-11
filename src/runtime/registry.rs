use super::cancellation::CancellationState;
use dashmap::DashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

pub(crate) struct TaskControl {
    pub(crate) cancelled: AtomicBool,
    pub(crate) finished: AtomicBool,
    pub(crate) token: Arc<CancellationState>,
}

pub(crate) struct TaskRegistry {
    next_id: AtomicU64,
    tasks: DashMap<u64, Arc<TaskControl>>,
}

impl TaskRegistry {
    pub(crate) fn new() -> Self {
        Self {
            next_id: AtomicU64::new(1),
            tasks: DashMap::new(),
        }
    }

    pub(crate) fn register(&self) -> (u64, Arc<TaskControl>) {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let control = Arc::new(TaskControl {
            cancelled: AtomicBool::new(false),
            finished: AtomicBool::new(false),
            token: CancellationState::new(),
        });
        self.tasks.insert(id, Arc::clone(&control));
        (id, control)
    }

    pub(crate) fn remove(&self, id: u64) {
        self.tasks.remove(&id);
    }

    pub(crate) fn active_count(&self) -> usize {
        self.tasks.len()
    }
}
