#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Domain types shared by every PES crate. Depends on no other PES crate.

pub mod error;
pub mod exceptions;
pub mod finding;
pub mod flow;
pub mod fs;
pub mod profile;
pub mod project;
pub mod standard;

pub use error::{PesError, Result};
pub use exceptions::{Exception, Exceptions};
pub use finding::{CheckResult, Finding, Report, Severity, Status};
pub use profile::Profile;
pub use project::{Part, ProjectConfig, PES_DIR};
pub use standard::{Layer, Level, Standard};

/// Version of the PES tool itself (taken from the workspace).
pub const PES_VERSION: &str = env!("CARGO_PKG_VERSION");
