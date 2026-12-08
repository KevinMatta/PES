//! Lets an agent use a running web app: open it, read what is on screen, click, type and take
//! screenshots, over the Chrome DevTools Protocol on localhost. A headless browser stays alive
//! between invocations; its port is remembered per working directory.

mod cdp;
mod page;
mod session;

pub use page::Page;
pub use session::{start, stop};
