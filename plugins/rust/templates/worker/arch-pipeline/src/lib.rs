#![forbid(unsafe_code)]
//! Typed data pipeline over an iterator:
//!
//! - `stage`: the `Stage` trait, composition (`then`) and the runner that separates accepted and rejected items.
//! - `sales`: the example stages (parse, normalize) and the aggregation. Pure functions, no I/O.
//! - `report`: renders the result in its output format.
//! - `telemetry`: logging setup used by `main`.

pub mod report;
pub mod sales;
pub mod stage;
pub mod telemetry;
