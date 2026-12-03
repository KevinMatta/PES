//! Typed errors. `main` maps them to process exit codes.

use thiserror::Error;

/// Exit code for invalid user input (sysexits EX_DATAERR).
pub const EXIT_INVALID_INPUT: u8 = 65;
/// Exit code for failures while computing a result (sysexits EX_SOFTWARE).
pub const EXIT_FAILURE: u8 = 70;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum AppError {
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("the sum does not fit in a 64-bit integer")]
    Overflow,
}

impl AppError {
    /// Process exit code for this error. Clap reports usage errors with code 2 by itself.
    #[must_use]
    pub fn exit_code(&self) -> u8 {
        match self {
            Self::InvalidInput(_) => EXIT_INVALID_INPUT,
            Self::Overflow => EXIT_FAILURE,
        }
    }
}
