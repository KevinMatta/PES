//! Message handlers. Business logic lives behind the `Handler` trait.

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::sync::Arc;

use thiserror::Error;
use tokio::sync::Mutex;

use crate::queue::Message;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum HandlerError {
    /// Worth retrying (timeout, dependency briefly unavailable).
    #[error("transient failure: {0}")]
    Transient(String),
    /// Retrying cannot help (bad payload); the message goes to the dead letters.
    #[error("permanent failure: {0}")]
    Permanent(String),
}

/// Processes one message. Handlers must be idempotent: handling the same message twice has the effect of once.
pub trait Handler: Send + Sync {
    fn handle(&self, message: &Message) -> impl Future<Output = Result<(), HandlerError>> + Send;
}

/// Example handler: counts the words of each payload and stores the count under the message id.
/// Storing by id makes it idempotent by construction.
#[derive(Debug, Clone, Default)]
pub struct WordCountHandler {
    counts: Arc<Mutex<HashMap<String, usize>>>,
}

impl WordCountHandler {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    pub async fn count_for(&self, id: &str) -> Option<usize> {
        self.counts.lock().await.get(id).copied()
    }
}

impl Handler for WordCountHandler {
    async fn handle(&self, message: &Message) -> Result<(), HandlerError> {
        let words = message.payload.split_whitespace().count();
        if words == 0 {
            return Err(HandlerError::Permanent("payload has no words".to_owned()));
        }
        self.counts.lock().await.insert(message.id.clone(), words);
        Ok(())
    }
}

/// Skips messages whose id was already handled successfully. Wrap any handler whose effect is not
/// naturally idempotent. The set is in memory: use a durable store when duplicates can span restarts.
#[derive(Debug, Default)]
pub struct Idempotent<H> {
    inner: H,
    done: Mutex<HashSet<String>>,
}

impl<H: Handler> Idempotent<H> {
    pub fn new(inner: H) -> Self {
        Self {
            inner,
            done: Mutex::new(HashSet::new()),
        }
    }
}

impl<H: Handler> Handler for Idempotent<H> {
    async fn handle(&self, message: &Message) -> Result<(), HandlerError> {
        if self.done.lock().await.contains(&message.id) {
            tracing::debug!(id = %message.id, "duplicate message skipped");
            return Ok(());
        }
        self.inner.handle(message).await?;
        self.done.lock().await.insert(message.id.clone());
        Ok(())
    }
}
