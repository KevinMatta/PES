//! `pes` entry point. Parsing and dispatch only; behaviour lives in the library crates.

mod app;
mod cli;
mod commands;
mod render;

use clap::Parser;

fn main() {
    let cli = cli::Cli::parse();
    match commands::dispatch(cli) {
        Ok(code) => std::process::exit(code),
        Err(err) => {
            eprintln!("error: {err:#}");
            std::process::exit(2);
        }
    }
}
