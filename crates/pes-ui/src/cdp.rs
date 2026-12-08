//! Minimal blocking client for the DevTools Protocol: one request, one response.

use anyhow::{anyhow, bail, Context, Result};
use serde_json::{json, Value};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;
use tungstenite::{Message, WebSocket};

const TIMEOUT: Duration = Duration::from_secs(30);

fn connect_tcp(port: u16) -> Result<TcpStream> {
    let stream = TcpStream::connect(("127.0.0.1", port))
        .with_context(|| format!("no browser is listening on port {port}; run `pes ui open <url>`"))?;
    stream.set_read_timeout(Some(TIMEOUT))?;
    stream.set_write_timeout(Some(TIMEOUT))?;
    Ok(stream)
}

/// GET a JSON document from the browser's HTTP endpoint.
pub fn http_json(port: u16, path: &str) -> Result<Value> {
    let mut stream = connect_tcp(port)?;
    write!(stream, "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n")?;
    let mut response = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let read = stream.read(&mut chunk)?;
        response.extend_from_slice(&chunk[..read]);
        if let Some(body) = complete_body(&response) {
            return serde_json::from_slice(body).context("the browser sent invalid JSON");
        }
        if read == 0 {
            bail!("the browser closed the connection before sending {path}");
        }
    }
}

/// The body of an HTTP response once `Content-Length` bytes have arrived.
fn complete_body(response: &[u8]) -> Option<&[u8]> {
    let split = response.windows(4).position(|w| w == b"\r\n\r\n")?;
    let head = String::from_utf8_lossy(&response[..split]).to_ascii_lowercase();
    let length: usize = head.lines().find_map(|line| line.strip_prefix("content-length:")).and_then(|value| value.trim().parse().ok())?;
    response.get(split + 4..split + 4 + length)
}

pub struct Client {
    socket: WebSocket<TcpStream>,
    next_id: u64,
}

impl Client {
    pub fn connect(port: u16, url: &str) -> Result<Self> {
        let (socket, _) = tungstenite::client(url, connect_tcp(port)?).map_err(|e| anyhow!("websocket handshake failed: {e}"))?;
        Ok(Self { socket, next_id: 0 })
    }

    /// Send one command and wait for its result, skipping the events in between.
    pub fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.next_id += 1;
        let id = self.next_id;
        let request = json!({ "id": id, "method": method, "params": params });
        self.socket.send(Message::text(request.to_string()))?;
        loop {
            let message = self.socket.read()?;
            if !message.is_text() {
                continue;
            }
            let reply: Value = serde_json::from_str(message.to_text()?)?;
            if reply["id"].as_u64() != Some(id) {
                continue;
            }
            if let Some(error) = reply.get("error") {
                bail!("{method} failed: {}", error["message"].as_str().unwrap_or("unknown error"));
            }
            return Ok(reply["result"].clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::complete_body;

    #[test]
    fn body_is_returned_only_when_complete() {
        let full = b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\n[{}]";
        assert_eq!(complete_body(full), Some(&b"[{}]"[..]));
        assert_eq!(complete_body(&full[..full.len() - 1]), None);
    }
}
