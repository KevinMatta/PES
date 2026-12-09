//! Lets an agent use a running web app: open it, read what is on screen, click, type and take
//! screenshots, over the Chrome DevTools Protocol on localhost. A headless browser stays alive
//! between invocations; its port is remembered per working directory.

mod cdp;
mod page;
mod run;
mod session;

pub use page::Page;
pub use run::{run_flow, Failure};
pub use session::{start, stop};

/// Whether a browser is already running for this directory.
pub fn is_running() -> anyhow::Result<bool> {
    Ok(session::live_port()?.is_some())
}
