#![forbid(unsafe_code)]
//! Background worker built as a handler pipeline:
//!
//! `Queue` (where messages come from) -> `Worker` (retry, dead letter, shutdown) -> `Handler` (business logic).
//!
//! The worker only knows the `Queue` and `Handler` traits, so a real broker or a different
//! handler can replace the in-memory ones without touching the loop.

pub mod handler;
pub mod queue;
pub mod shutdown;
pub mod telemetry;
pub mod worker;
