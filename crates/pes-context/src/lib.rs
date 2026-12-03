#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Context engineering: repository map (tree-sitter), task context builder, token metrics.
//! Principle: retrieve selectively and structurally instead of reading whole repositories.

pub mod arch;
pub mod map;
pub mod metrics;
pub mod prompt;
pub mod task;

pub use map::{build_map, render_map, Endpoint, FileEntry, RepoMap, Symbol};
pub use task::{task_context, TaskContext};
