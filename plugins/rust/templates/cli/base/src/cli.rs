//! Argument parsing. No behaviour lives here: `commands::dispatch` does the work.

use clap::{Args, Parser, Subcommand};

#[derive(Debug, Parser)]
#[command(version, about)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Print a greeting.
    Greet(GreetArgs),
    /// Add integers and print the total.
    Sum(SumArgs),
}

#[derive(Debug, Args)]
pub struct GreetArgs {
    /// Who to greet.
    #[arg(long, default_value = "world")]
    pub name: String,
    /// Print the greeting in capital letters.
    #[arg(long)]
    pub shout: bool,
}

#[derive(Debug, Args)]
pub struct SumArgs {
    /// Integers to add.
    #[arg(required = true, allow_hyphen_values = true)]
    pub values: Vec<i64>,
}
