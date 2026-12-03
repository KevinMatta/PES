//! The handler loop: receive, handle with retries, dead-letter, stop gracefully.

use std::sync::Arc;

use tokio_util::sync::CancellationToken;

use crate::handler::{Handler, HandlerError};
use crate::queue::{Message, Queue};

/// What happened during one `run`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Summary {
    pub processed: usize,
    pub dead_lettered: usize,
}

#[derive(Debug)]
pub struct Worker<Q, H> {
    queue: Arc<Q>,
    handler: H,
    max_attempts: u32,
}

impl<Q: Queue, H: Handler> Worker<Q, H> {
    pub fn new(queue: Arc<Q>, handler: H, max_attempts: u32) -> Self {
        Self {
            queue,
            handler,
            max_attempts: max_attempts.max(1),
        }
    }

    /// Handles messages until the queue is closed and drained or `shutdown` is cancelled.
    /// A message that is being handled when the shutdown arrives is finished first.
    pub async fn run(&self, shutdown: CancellationToken) -> Summary {
        let mut summary = Summary::default();
        while let Some(message) = self.next_message(&shutdown).await {
            match self.handle_with_retries(&message).await {
                Ok(()) => summary.processed += 1,
                Err(reason) => {
                    tracing::warn!(id = %message.id, %reason, "message dead-lettered");
                    self.queue.dead_letter(message, reason).await;
                    summary.dead_lettered += 1;
                }
            }
        }
        tracing::info!(?summary, "worker stopped");
        summary
    }

    async fn next_message(&self, shutdown: &CancellationToken) -> Option<Message> {
        tokio::select! {
            () = shutdown.cancelled() => None,
            message = self.queue.receive() => message,
        }
    }

    async fn handle_with_retries(&self, message: &Message) -> Result<(), String> {
        let mut last_error = String::new();
        for attempt in 1..=self.max_attempts {
            match self.handler.handle(message).await {
                Ok(()) => return Ok(()),
                Err(error @ HandlerError::Permanent(_)) => return Err(error.to_string()),
                Err(error) => {
                    tracing::warn!(id = %message.id, attempt, %error, "attempt failed");
                    last_error = error.to_string();
                }
            }
        }
        Err(format!(
            "gave up after {} attempts: {last_error}",
            self.max_attempts
        ))
    }
}
