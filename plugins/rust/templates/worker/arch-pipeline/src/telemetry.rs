//! Logging with `tracing` to stderr (stdout carries the results). Control verbosity with `RUST_LOG`.

use tracing_subscriber::EnvFilter;

/// Installs the global subscriber.
///
/// # Errors
/// Fails when a global subscriber is already installed.
pub fn init() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .try_init()
}
