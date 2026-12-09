//! The actions an agent can perform on the open page.

use crate::cdp::{self, Client};
use crate::session;
use anyhow::{bail, Context, Result};
use base64::{engine::general_purpose::STANDARD, Engine as _};
use serde_json::{json, Value};
use std::path::Path;
use std::time::{Duration, Instant};

const HELPERS: &str = include_str!("page.js");
const WAIT: Duration = Duration::from_secs(10);

pub struct Page {
    client: Client,
}

impl Page {
    /// Attach to the tab of the browser started for this directory.
    pub fn attach() -> Result<Self> {
        let port = session::live_port()?.context("no app is open; run `pes ui open <url>` first")?;
        let targets = cdp::http_json(port, "/json/list")?;
        let url = targets
            .as_array()
            .and_then(|list| list.iter().find(|t| t["type"] == "page"))
            .and_then(|t| t["webSocketDebuggerUrl"].as_str())
            .context("the browser has no open page")?;
        Ok(Self { client: Client::connect(port, url)? })
    }

    pub fn open(&mut self, url: &str) -> Result<()> {
        self.client.call("Page.enable", json!({}))?;
        // Installed before the app's own scripts, so errors during startup are recorded.
        self.client.call("Page.addScriptToEvaluateOnNewDocument", json!({ "source": HELPERS }))?;
        let result = self.client.call("Page.navigate", json!({ "url": url }))?;
        if let Some(error) = result["errorText"].as_str() {
            bail!("could not open {url}: {error} (is the dev server running?)");
        }
        self.wait_until("document.readyState === 'complete'", "the page to load")
    }

    /// Forget what the previous run left behind: the loaded document, cookies and storage.
    /// Leaving for a blank page matters because a change of `#fragment` does not reload.
    pub fn reset(&mut self, origin: &str) -> Result<()> {
        self.open("about:blank")?;
        self.client.call("Network.clearBrowserCookies", json!({}))?;
        self.client.call("Storage.clearDataForOrigin", json!({ "origin": origin, "storageTypes": "all" }))?;
        Ok(())
    }

    fn evaluate(&mut self, expression: &str) -> Result<Value> {
        let params = json!({ "expression": expression, "returnByValue": true, "awaitPromise": true });
        let result = self.client.call("Runtime.evaluate", params)?;
        if let Some(details) = result.get("exceptionDetails") {
            bail!("page script failed: {}", details["text"].as_str().unwrap_or("exception"));
        }
        Ok(result["result"]["value"].clone())
    }

    fn helper(&mut self, call: &str) -> Result<Value> {
        self.evaluate(HELPERS)?;
        self.evaluate(&format!("window.__pes.{call}"))
    }

    fn wait_until(&mut self, condition: &str, what: &str) -> Result<()> {
        let deadline = Instant::now() + WAIT;
        loop {
            // A navigation in progress can destroy the script context; keep trying until the deadline.
            if matches!(self.evaluate(condition), Ok(Value::Bool(true))) {
                return Ok(());
            }
            if Instant::now() > deadline {
                bail!("timed out waiting for {what}");
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    /// Compact list of what the user can see and use.
    pub fn snapshot(&mut self) -> Result<String> {
        Ok(self.helper("snapshot()")?.as_str().unwrap_or_default().to_string())
    }

    /// Poll a helper until `ready` accepts its answer: apps render after the page has loaded.
    fn wait_for(&mut self, call: &str, ready: fn(&Value) -> bool) -> Result<Value> {
        let deadline = Instant::now() + WAIT;
        loop {
            let value = self.helper(call);
            let accepted = value.as_ref().is_ok_and(ready);
            if accepted || Instant::now() > deadline {
                return value;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    pub fn click(&mut self, target: &str) -> Result<()> {
        let call = format!("locate({})", Value::from(target));
        let point = self.wait_for(&call, |p| !p.is_null() && p["disabled"] != true)?;
        if point.is_null() {
            bail!("nothing visible matches `{target}`; run `pes ui snapshot`");
        }
        if point["disabled"] == true {
            bail!("`{target}` is disabled");
        }
        for kind in ["mousePressed", "mouseReleased"] {
            let params = json!({ "type": kind, "x": point["x"], "y": point["y"], "button": "left", "clickCount": 1 });
            self.client.call("Input.dispatchMouseEvent", params)?;
        }
        Ok(())
    }

    /// Replace the content of a field, optionally pressing Enter afterwards.
    pub fn fill(&mut self, target: &str, text: &str, enter: bool) -> Result<()> {
        if self.wait_for(&format!("focus({})", Value::from(target)), |found| *found == true)? != true {
            bail!("no field matches `{target}`; run `pes ui snapshot`");
        }
        if text.is_empty() {
            // Inserting nothing leaves the selected text in place; delete it instead.
            for kind in ["keyDown", "keyUp"] {
                let params = json!({ "type": kind, "key": "Delete", "code": "Delete", "windowsVirtualKeyCode": 46 });
                self.client.call("Input.dispatchKeyEvent", params)?;
            }
        } else {
            self.client.call("Input.insertText", json!({ "text": text }))?;
        }
        if enter {
            for kind in ["keyDown", "keyUp"] {
                let params = json!({ "type": kind, "key": "Enter", "code": "Enter", "windowsVirtualKeyCode": 13, "text": "\r" });
                self.client.call("Input.dispatchKeyEvent", params)?;
            }
        }
        Ok(())
    }

    /// Succeeds once the visible text of the page contains `text`.
    pub fn expect(&mut self, text: &str) -> Result<()> {
        let condition = format!("document.body.innerText.includes({})", Value::from(text));
        self.wait_until(&condition, &format!("the text `{text}`"))
    }

    /// Succeeds once the visible text of the page no longer contains `text`.
    pub fn absent(&mut self, text: &str) -> Result<()> {
        let condition = format!("!document.body.innerText.includes({})", Value::from(text));
        self.wait_until(&condition, &format!("the text `{text}` to disappear"))
    }

    /// Succeeds once the checkbox or radio called `target` is checked.
    pub fn checked(&mut self, target: &str) -> Result<()> {
        if self.wait_for(&format!("checked({})", Value::from(target)), |checked| *checked == true)? != true {
            bail!("`{target}` is not checked");
        }
        Ok(())
    }

    pub fn screenshot(&mut self, path: &Path) -> Result<()> {
        let result = self.client.call("Page.captureScreenshot", json!({ "format": "png" }))?;
        let data = result["data"].as_str().context("the browser returned no image")?;
        if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, STANDARD.decode(data)?)?;
        Ok(())
    }

    /// Script errors and `console.error` calls since the page was opened.
    pub fn errors(&mut self) -> Result<Vec<String>> {
        let value = self.helper("errors()")?;
        Ok(serde_json::from_value(value)?)
    }
}
