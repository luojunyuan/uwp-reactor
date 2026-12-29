use std::any::Any;

use crate::component::{PendingMessage, SharedQueue};
use crate::declaration::Key;

pub(crate) fn enqueue(
    queue: &SharedQueue,
    path: Vec<Key>,
    message: Box<dyn Any + Send>,
) -> Option<bool> {
    queue
        .lock()
        .expect("component message queue mutex poisoned")
        .enqueue(path, message)
}

pub(crate) fn restore_front(queue: &SharedQueue, message: PendingMessage) {
    let mut queue = queue
        .lock()
        .expect("component message queue mutex poisoned");
    queue.messages.push_front(message);
    queue.wake_pending = true;
}
