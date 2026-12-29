use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, Weak};

#[derive(Clone)]
pub struct CancellationToken {
    control: Arc<TaskControl>,
}

impl CancellationToken {
    pub fn is_cancelled(&self) -> bool {
        self.control.cancelled.load(Ordering::Acquire)
    }
}

#[derive(Clone)]
pub struct ComponentTask {
    control: Arc<TaskControl>,
}

impl ComponentTask {
    pub fn cancel(&self) {
        self.control.cancel();
    }

    pub fn is_cancelled(&self) -> bool {
        self.control.cancelled.load(Ordering::Acquire)
    }
}

struct TaskControl {
    cancelled: AtomicBool,
}

impl TaskControl {
    fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
}

#[derive(Clone, Default)]
pub struct TaskGroup {
    controls: Arc<Mutex<Vec<Weak<TaskControl>>>>,
}

impl TaskGroup {
    pub(crate) fn spawn(
        &self,
        work: impl FnOnce(CancellationToken) + Send + 'static,
    ) -> ComponentTask {
        let control = Arc::new(TaskControl {
            cancelled: AtomicBool::new(false),
        });
        self.controls
            .lock()
            .expect("component task group mutex poisoned")
            .push(Arc::downgrade(&control));
        let token = CancellationToken {
            control: Arc::clone(&control),
        };
        std::thread::spawn(move || work(token));
        ComponentTask { control }
    }

    pub(crate) fn cancel_all(&self) {
        let mut controls = self
            .controls
            .lock()
            .expect("component task group mutex poisoned");
        controls.retain(|weak| {
            let Some(control) = weak.upgrade() else {
                return false;
            };
            control.cancel();
            true
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::Ordering;

    #[test]
    fn task_group_cancels_registered_tasks() {
        let group = TaskGroup::default();
        let task = group.spawn(|token| {
            while !token.is_cancelled() {
                std::thread::yield_now();
            }
        });
        group.cancel_all();
        assert!(task.is_cancelled());
        assert!(task.control.cancelled.load(Ordering::Acquire));
    }
}
