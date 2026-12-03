#![allow(clippy::print_stdout, clippy::print_stderr)]
//! The only place that writes to the terminal. Results go to stdout, errors to stderr.

pub fn print_line(text: &str) {
    println!("{text}");
}

pub fn print_error(text: &str) {
    eprintln!("error: {text}");
}
