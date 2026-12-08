//! Starting, finding and stopping the headless browser.

use crate::cdp::{self, Client};
use anyhow::{bail, Context, Result};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const KNOWN_PATHS: &[&str] = &[
    r"C:\Program Files\Google\Chrome\Application\chrome.exe",
    r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe",
    r"C:\Program Files\Microsoft\Edge\Application\msedge.exe",
    "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
];
const KNOWN_NAMES: &[&str] = &["google-chrome", "chromium", "chromium-browser", "microsoft-edge"];

/// One session per working directory, so parallel worktrees do not share a browser.
fn session_dir() -> Result<PathBuf> {
    let cwd = std::env::current_dir()?;
    let digest = Sha256::digest(cwd.to_string_lossy().as_bytes());
    let key: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    Ok(std::env::temp_dir().join("pes-ui").join(key))
}

fn browser_path() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("PES_BROWSER") {
        return Ok(PathBuf::from(path));
    }
    KNOWN_PATHS
        .iter()
        .map(PathBuf::from)
        .find(|p| p.is_file())
        .or_else(|| KNOWN_NAMES.iter().find_map(|name| which::which(name).ok()))
        .context("no Chrome, Edge or Chromium found; set PES_BROWSER to its executable")
}

/// The debugging port the browser wrote, if it is still answering.
pub fn live_port() -> Result<Option<u16>> {
    let port_file = session_dir()?.join("DevToolsActivePort");
    let Ok(text) = std::fs::read_to_string(port_file) else {
        return Ok(None);
    };
    let port = text.lines().next().and_then(|line| line.trim().parse::<u16>().ok());
    Ok(port.filter(|p| cdp::http_json(*p, "/json/version").is_ok()))
}

/// Start a headless browser, or reuse the one already running for this directory.
pub fn start() -> Result<u16> {
    if let Some(port) = live_port()? {
        return Ok(port);
    }
    let dir = session_dir()?;
    std::fs::create_dir_all(&dir)?;
    remove_if_present(&dir.join("DevToolsActivePort"))?;
    let mut command = Command::new(browser_path()?);
    command
        .arg("--headless=new")
        .arg("--remote-debugging-port=0")
        .arg(format!("--user-data-dir={}", dir.display()))
        .args(["--no-first-run", "--no-default-browser-check", "--window-size=1280,800"])
        .arg("about:blank")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    // The browser outlives this process on purpose; `pes ui close` ends it.
    command.spawn().context("could not start the browser")?;
    let deadline = Instant::now() + Duration::from_secs(20);
    while Instant::now() < deadline {
        if let Some(port) = live_port()? {
            return Ok(port);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    bail!("the browser did not open its debugging port within 20 seconds")
}

/// Ask the browser to exit. Returns false when none was running.
pub fn stop() -> Result<bool> {
    let Some(port) = live_port()? else {
        return Ok(false);
    };
    let version = cdp::http_json(port, "/json/version")?;
    let url = version["webSocketDebuggerUrl"].as_str().context("no browser websocket")?;
    Client::connect(port, url)?.call("Browser.close", json!({}))?;
    remove_if_present(&session_dir()?.join("DevToolsActivePort"))?;
    Ok(true)
}

fn remove_if_present(path: &Path) -> Result<()> {
    match std::fs::remove_file(path) {
        Err(error) if error.kind() != std::io::ErrorKind::NotFound => Err(error.into()),
        _ => Ok(()),
    }
}
