#![forbid(unsafe_code)]
//! HTTP service split in layers:
//!
//! - `http`: routing, extraction and response mapping only.
//! - `domain`: business rules, independent of HTTP.
//! - `validation`: input rules that turn raw request values into domain values.
//! - `problem`: RFC 9457 problem details for every error response.
//! - `config`, `telemetry`, `shutdown`: process concerns used by `main`.

pub mod config;
pub mod domain;
pub mod http;
pub mod problem;
pub mod shutdown;
pub mod telemetry;
pub mod validation;
