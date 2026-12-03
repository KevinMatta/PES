#![forbid(unsafe_code)]
//! Command line tool, split in layers:
//!
//! - `cli`: argument parsing only (clap).
//! - `commands`: the behaviour, pure functions that return text or a typed error.
//! - `error`: typed errors and their exit codes.
//! - `output`: the only module that writes to the terminal.

pub mod cli;
pub mod commands;
pub mod error;
pub mod output;
