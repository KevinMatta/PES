use pes_core::{PesError, Result};
use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Outcome {
    pub success: bool,
    /// Last lines of combined stdout+stderr.
    pub tail: String,
}

fn drain<R: Read + Send + 'static>(mut r: R, buf: Arc<Mutex<Vec<u8>>>) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        let mut chunk = [0u8; 8192];
        while let Ok(n) = r.read(&mut chunk) {
            if n == 0 {
                break;
            }
            if let Ok(mut b) = buf.lock() {
                b.extend_from_slice(&chunk[..n]);
            }
        }
    })
}

pub fn run_command(program: &Path, args: &[String], cwd: &Path, timeout_secs: u64) -> Result<Outcome> {
    let mut child = Command::new(program)
        .args(args)
        .current_dir(cwd)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| PesError::msg(format!("cannot start {}: {e}", program.display())))?;

    let buf = Arc::new(Mutex::new(Vec::new()));
    let mut handles = Vec::new();
    if let Some(o) = child.stdout.take() {
        handles.push(drain(o, buf.clone()));
    }
    if let Some(e) = child.stderr.take() {
        handles.push(drain(e, buf.clone()));
    }

    let deadline = Instant::now() + Duration::from_secs(timeout_secs);
    let (success, timed_out) = loop {
        match child.try_wait() {
            Ok(Some(status)) => break (status.success(), false),
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                break (false, true);
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(40)),
            Err(e) => return Err(PesError::msg(format!("waiting for {}: {e}", program.display()))),
        }
    };
    for h in handles {
        let _ = h.join();
    }
    let bytes = buf.lock().map(|b| b.clone()).unwrap_or_default();
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().collect();
    let start = lines.len().saturating_sub(25);
    let mut tail = lines[start..].join("\n");
    if timed_out {
        tail = format!("timed out after {timeout_secs}s\n{tail}");
    }
    Ok(Outcome { success, tail })
}
