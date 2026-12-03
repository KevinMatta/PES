//! Command layer: behaviour without any knowledge of argument parsing or the terminal.

pub mod greet;
pub mod sum;

use crate::cli::Command;
use crate::error::AppError;

/// Runs a parsed command and returns the text to show to the user.
///
/// # Errors
/// Returns the error of the selected command.
pub fn dispatch(command: Command) -> Result<String, AppError> {
    match command {
        Command::Greet(args) => greet::run(&args.name, args.shout),
        Command::Sum(args) => sum::run(&args.values),
    }
}
