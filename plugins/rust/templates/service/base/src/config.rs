//! Configuration read from the environment.

use std::net::SocketAddr;

use thiserror::Error;

const DEFAULT_ADDR: &str = "127.0.0.1:8080";

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("ADDR must be a socket address such as 127.0.0.1:8080, got `{0}`")]
    InvalidAddr(String),
}

#[derive(Debug, Clone, Copy)]
pub struct Config {
    pub addr: SocketAddr,
}

impl Config {
    /// Reads `ADDR` (default `127.0.0.1:8080`).
    ///
    /// # Errors
    /// `InvalidAddr` when `ADDR` is not a socket address.
    pub fn from_env() -> Result<Self, ConfigError> {
        let raw = std::env::var("ADDR").unwrap_or_else(|_| DEFAULT_ADDR.to_owned());
        let addr = raw.parse().map_err(|_| ConfigError::InvalidAddr(raw))?;
        Ok(Self { addr })
    }
}
