//! Queue abstraction and an in-memory implementation for development and tests.

use std::collections::VecDeque;
use std::future::Future;

use tokio::sync::{Mutex, Notify};

/// A unit of work. `id` is the idempotency key: the same id must have the same effect once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    pub id: String,
    pub payload: String,
}

impl Message {
    pub fn new(id: impl Into<String>, payload: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            payload: payload.into(),
        }
    }
}

/// Source of messages. Implement it for a real broker (SQS, RabbitMQ, ...) in an adapter module.
pub trait Queue: Send + Sync {
    /// Waits for the next message. `None` means the queue is closed and drained.
    fn receive(&self) -> impl Future<Output = Option<Message>> + Send;

    /// Parks a message that cannot be processed, with the reason, for later inspection.
    fn dead_letter(&self, message: Message, reason: String) -> impl Future<Output = ()> + Send;
}

#[derive(Debug, Default)]
struct State {
    pending: VecDeque<Message>,
    dead: Vec<(Message, String)>,
    closed: bool,
}

/// FIFO queue kept in memory. Single consumer.
#[derive(Debug, Default)]
pub struct InMemoryQueue {
    state: Mutex<State>,
    wakeup: Notify,
}

impl InMemoryQueue {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn push(&self, message: Message) {
        self.state.lock().await.pending.push_back(message);
        self.wakeup.notify_one();
    }

    /// No more messages will be pushed; `receive` returns `None` once the queue is drained.
    pub async fn close(&self) {
        self.state.lock().await.closed = true;
        self.wakeup.notify_one();
    }

    pub async fn dead_letters(&self) -> Vec<(Message, String)> {
        self.state.lock().await.dead.clone()
    }

    async fn try_receive(&self) -> Result<Message, bool> {
        let mut state = self.state.lock().await;
        state.pending.pop_front().ok_or(state.closed)
    }
}

impl Queue for InMemoryQueue {
    async fn receive(&self) -> Option<Message> {
        loop {
            match self.try_receive().await {
                Ok(message) => return Some(message),
                Err(true) => return None,
                Err(false) => self.wakeup.notified().await,
            }
        }
    }

    async fn dead_letter(&self, message: Message, reason: String) {
        self.state.lock().await.dead.push((message, reason));
    }
}
