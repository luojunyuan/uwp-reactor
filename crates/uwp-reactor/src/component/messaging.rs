use std::any::{Any, TypeId};
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use crate::declaration::Key;

pub(crate) type MessageDispatcher =
    Arc<dyn Fn(Vec<Key>, Box<dyn Any + Send>) -> bool + Send + Sync + 'static>;

pub(crate) struct PendingMessage {
    pub(crate) path: Vec<Key>,
    pub(crate) message: Box<dyn Any + Send>,
    pub(crate) sequence: u64,
}

#[derive(Default)]
pub(crate) struct MessageQueue {
    pub(crate) closed: bool,
    pub(crate) messages: VecDeque<PendingMessage>,
    pub(crate) next_sequence: u64,
    pub(crate) wake_pending: bool,
    pub(crate) waker: Option<Arc<dyn Fn() + Send + Sync>>,
}

pub(crate) type SharedQueue = Arc<Mutex<MessageQueue>>;

impl MessageQueue {
    pub(crate) fn enqueue(&mut self, path: Vec<Key>, message: Box<dyn Any + Send>) -> Option<bool> {
        if self.closed {
            return None;
        }
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.wrapping_add(1);
        self.messages.push_back(PendingMessage {
            path,
            message,
            sequence,
        });
        if self.wake_pending {
            Some(false)
        } else {
            self.wake_pending = true;
            Some(true)
        }
    }

    pub(crate) fn pop_front(&mut self) -> Option<PendingMessage> {
        let message = self.messages.pop_front();
        if self.messages.is_empty() {
            self.wake_pending = false;
        }
        message
    }

    pub(crate) fn close(&mut self) {
        self.closed = true;
        self.messages.clear();
        self.wake_pending = false;
    }
}

#[derive(Clone)]
pub(crate) struct ComponentQueueSender<M> {
    queue: SharedQueue,
    path: Vec<Key>,
    marker: std::marker::PhantomData<fn(M)>,
}

impl<M: Send + 'static> ComponentQueueSender<M> {
    pub(crate) fn send(&self, value: M) -> bool {
        let (accepted, wake) = {
            let mut queue = self.queue.lock().expect("component message queue poisoned");
            let Some(wake) = queue.enqueue(self.path.clone(), Box::new(value)) else {
                return false;
            };
            (true, if wake { queue.waker.clone() } else { None })
        };
        if let Some(wake) = wake {
            wake();
        }
        accepted
    }
}

pub(crate) fn sender<M>(queue: SharedQueue, path: Vec<Key>) -> ComponentQueueSender<M> {
    ComponentQueueSender {
        queue,
        path,
        marker: std::marker::PhantomData,
    }
}

pub(crate) fn callback_type<M: 'static>() -> TypeId {
    TypeId::of::<M>()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    #[test]
    fn queue_preserves_sequence_and_coalesces_wakes() {
        let wakes = Arc::new(AtomicUsize::new(0));
        let mut queue = MessageQueue {
            waker: Some({
                let wakes = Arc::clone(&wakes);
                Arc::new(move || {
                    wakes.fetch_add(1, Ordering::SeqCst);
                })
            }),
            ..Default::default()
        };
        assert_eq!(queue.enqueue(Vec::new(), Box::new(1u32)), Some(true));
        assert_eq!(queue.enqueue(Vec::new(), Box::new(2u32)), Some(false));
        assert_eq!(wakes.load(Ordering::SeqCst), 0);
        assert_eq!(queue.pop_front().unwrap().sequence, 0);
        assert_eq!(queue.pop_front().unwrap().sequence, 1);
        assert_eq!(queue.enqueue(Vec::new(), Box::new(3u32)), Some(true));
        queue.close();
        assert_eq!(queue.enqueue(Vec::new(), Box::new(4u32)), None);
    }
}
