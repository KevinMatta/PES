## Rust (edition 2024, tokio/axum/clap)
- Setup: `cargo fetch` (commit `Cargo.lock`). Check: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`. Warnings are errors (`.cargo/config.toml`).
- Layout: `src/lib.rs` holds all logic, `src/main.rs` is only the composition root (parse config, wire, run, map errors to exit codes). All tests are in `tests/` (integration style, plus `tests/architecture.rs` dependency rules); do not add inline `#[cfg(test)]` modules.
- Lints live in `Cargo.toml` `[lints]` and `clippy.toml` (thresholds: cognitive complexity 10, nesting 4, 5 arguments, 60 lines). Fix the code; never add `#[allow(...)]` to silence them.
- `#![forbid(unsafe_code)]` everywhere. No `unwrap()`, `expect()`, `todo!()`, `dbg!()` outside tests: return typed errors (`thiserror`) and propagate with `?`.
- No `println!`/`eprintln!` in `src/`: log with `tracing` (structured fields, not string formatting). The CLI stack prints only through `src/output.rs`.
- Services: handlers in `src/http/` stay thin (extract, validate, call `domain`, map the result); errors are RFC 9457 problem details via `ApiError`; validate all input in `src/validation.rs`; shut down gracefully on SIGTERM/Ctrl-C.
- Workers: handlers must be idempotent (message ids are the idempotency key); distinguish transient (retry) from permanent (dead letter) errors; honour the shutdown `CancellationToken`.
- Add dependencies only with a reason; keep versions pinned in `Cargo.toml` and `Cargo.lock`; run `cargo audit` before release.
