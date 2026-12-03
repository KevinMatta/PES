//! Minimal MCP server over stdio (newline-delimited JSON-RPC 2.0). It is a thin adapter: every
//! tool runs the corresponding `pes` CLI command in a subprocess, so MCP and CLI cannot drift,
//! and agents without MCP lose nothing. Tools are read-only by design.
//!
//! Lifecycle: the legacy `initialize` handshake is answered, but no method requires it, which
//! also works with the stateless revision of the protocol (2026-07-28) that removed it.

use crate::cli::McpArgs;
use anyhow::Result;
use serde_json::{json, Value};
use std::io::{BufRead, Write};
use std::path::Path;
use std::process::Command;

const DEFAULT_PROTOCOL: &str = "2025-11-25";

fn tools() -> Value {
    let path = json!({"type": "string", "description": "Project directory (default: current)"});
    json!([
        {
            "name": "pes_validate",
            "description": "Run PES quality checks on a project. Returns errors, warnings, standards passed/failed, exemptions and suggested fixes. Use phase=fast while working, full before finishing.",
            "inputSchema": {"type": "object", "properties": {
                "path": path, "phase": {"type": "string", "enum": ["fast", "full"]},
                "scope": {"type": "string", "description": "Limit to a file or directory"},
                "category": {"type": "string"}, "standard": {"type": "string", "description": "Only this standard id"}}}
        },
        {
            "name": "pes_gate",
            "description": "Pre-integration gate: full validation grouped by stage plus diff review.",
            "inputSchema": {"type": "object", "properties": {"path": path, "base": {"type": "string", "description": "Git ref to diff against (default HEAD)"}}}
        },
        {
            "name": "pes_standards_list",
            "description": "List standards, optionally those active for a project.",
            "inputSchema": {"type": "object", "properties": {"category": {"type": "string"}, "level": {"type": "string"}, "project": path}}
        },
        {
            "name": "pes_standards_show",
            "description": "Show one standard in full (rationale, examples, enforcement).",
            "inputSchema": {"type": "object", "properties": {"id": {"type": "string"}}, "required": ["id"]}
        },
        {
            "name": "pes_context",
            "description": "Candidate files, dependencies, tests, contracts, docs and standards for a task. Read before editing; do not read the whole repository.",
            "inputSchema": {"type": "object", "properties": {"task": {"type": "string"}, "path": path}, "required": ["task"]}
        },
        {
            "name": "pes_map",
            "description": "Compact structural map of the repository (symbols, endpoints, components).",
            "inputSchema": {"type": "object", "properties": {"path": path, "scope": {"type": "string"}, "max_lines": {"type": "integer"}}}
        },
        {
            "name": "pes_audit",
            "description": "Scoped audit: checks for a file/directory/category plus the standards that need judgment.",
            "inputSchema": {"type": "object", "properties": {"scope": {"type": "string"}, "path": path, "category": {"type": "string"}}}
        },
        {
            "name": "pes_arch_graph",
            "description": "Module dependency graph (Mermaid) with dependency-cycle detection.",
            "inputSchema": {"type": "object", "properties": {"path": path, "scope": {"type": "string"}, "depth": {"type": "integer"}}}
        }
    ])
}

fn s(args: &Value, key: &str) -> Option<String> {
    args.get(key).and_then(Value::as_str).map(str::to_string)
}

/// CLI arguments for a tool call. Flag values use `--flag=value` and positionals follow `--`,
/// so a value can never be parsed as a flag.
fn cli_args(tool: &str, a: &Value) -> Option<Vec<String>> {
    let mut v: Vec<String> = Vec::new();
    let opt = |v: &mut Vec<String>, flag: &str, key: &str| {
        if let Some(x) = s(a, key) {
            v.push(format!("--{flag}={x}"));
        }
    };
    match tool {
        "pes_validate" => {
            v.push("validate".into());
            opt(&mut v, "path", "path");
            opt(&mut v, "phase", "phase");
            opt(&mut v, "scope", "scope");
            opt(&mut v, "category", "category");
            opt(&mut v, "standard", "standard");
        }
        "pes_gate" => {
            v.push("gate".into());
            opt(&mut v, "path", "path");
            opt(&mut v, "base", "base");
        }
        "pes_standards_list" => {
            v.extend(["standards".into(), "list".into()]);
            opt(&mut v, "category", "category");
            opt(&mut v, "level", "level");
            opt(&mut v, "project", "project");
        }
        "pes_standards_show" => {
            v.extend(["standards".into(), "show".into(), "--".into(), s(a, "id")?]);
        }
        "pes_context" => {
            v.push("context".into());
            opt(&mut v, "path", "path");
            v.extend(["--".into(), s(a, "task")?]);
        }
        "pes_map" => {
            v.push("map".into());
            opt(&mut v, "path", "path");
            opt(&mut v, "scope", "scope");
            if let Some(n) = a.get("max_lines").and_then(Value::as_u64) {
                v.push(format!("--max-lines={n}"));
            }
        }
        "pes_audit" => {
            v.push("audit".into());
            opt(&mut v, "path", "path");
            opt(&mut v, "category", "category");
            if let Some(sc) = s(a, "scope") {
                v.extend(["--".into(), sc]);
            }
        }
        "pes_arch_graph" => {
            v.extend(["arch".into(), "graph".into()]);
            opt(&mut v, "path", "path");
            opt(&mut v, "scope", "scope");
            if let Some(n) = a.get("depth").and_then(Value::as_u64) {
                v.push(format!("--depth={n}"));
            }
        }
        _ => return None,
    }
    Some(v)
}

fn run_cli(exe: &Path, args: &[String]) -> (String, i32) {
    match Command::new(exe).args(args).output() {
        Ok(o) => {
            let mut text = String::from_utf8_lossy(&o.stdout).to_string();
            let err = String::from_utf8_lossy(&o.stderr);
            if !err.trim().is_empty() {
                text.push_str(&format!("\n[stderr]\n{err}"));
            }
            (text, o.status.code().unwrap_or(-1))
        }
        Err(e) => (format!("cannot run pes: {e}"), -1),
    }
}

fn error(id: &Value, code: i64, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// Handle one JSON-RPC message; `None` for notifications (no response).
pub fn handle(msg: &Value, exe: &Path) -> Option<Value> {
    let id = msg.get("id")?.clone();
    let method = msg.get("method").and_then(Value::as_str).unwrap_or("");
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let result = match method {
        "initialize" => json!({
            "protocolVersion": params.get("protocolVersion").and_then(Value::as_str).unwrap_or(DEFAULT_PROTOCOL),
            "capabilities": {"tools": {}},
            "serverInfo": {"name": "pes", "version": pes_core::PES_VERSION},
            "instructions": "PES engineering standards. Call pes_context before editing, pes_validate (phase fast) while working and pes_gate before finishing. Tools are read-only."
        }),
        "ping" => json!({}),
        "tools/list" => json!({"tools": tools()}),
        "tools/call" => {
            let name = params.get("name").and_then(Value::as_str).unwrap_or("");
            let args = params.get("arguments").cloned().unwrap_or(Value::Null);
            let Some(argv) = cli_args(name, &args) else {
                return Some(error(&id, -32602, &format!("unknown tool or missing required argument for '{name}'")));
            };
            let (text, code) = run_cli(exe, &argv);
            json!({"content": [{"type": "text", "text": format!("{text}\n(exit code {code})")}], "isError": !(0..=1).contains(&code)})
        }
        other => return Some(error(&id, -32601, &format!("method not found: {other}"))),
    };
    Some(json!({"jsonrpc": "2.0", "id": id, "result": result}))
}

pub fn run_mcp(_a: McpArgs) -> Result<i32> {
    let exe = std::env::current_exe()?;
    let stdin = std::io::stdin();
    let mut out = std::io::stdout();
    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let response = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&msg, &exe),
            Err(e) => Some(error(&Value::Null, -32700, &format!("parse error: {e}"))),
        };
        if let Some(r) = response {
            writeln!(out, "{}", serde_json::to_string(&r)?)?;
            out.flush()?;
        }
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn initialize_echoes_version_and_notifications_get_no_reply() {
        let r = handle(&json!({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26"}}), Path::new("pes"))
            .unwrap();
        assert_eq!(r["result"]["protocolVersion"], "2025-03-26");
        assert!(handle(&json!({"jsonrpc":"2.0","method":"notifications/initialized"}), Path::new("pes")).is_none());
    }

    #[test]
    fn lists_tools_without_initializing_first() {
        let r = handle(&json!({"jsonrpc":"2.0","id":"a","method":"tools/list"}), Path::new("pes")).unwrap();
        let names: Vec<&str> = r["result"]["tools"].as_array().unwrap().iter().filter_map(|t| t["name"].as_str()).collect();
        assert!(names.contains(&"pes_validate") && names.contains(&"pes_context"));
    }

    #[test]
    fn values_cannot_become_flags() {
        let a = cli_args("pes_context", &json!({"task": "--path=/etc", "path": "x"})).unwrap();
        assert_eq!(a, vec!["context", "--path=x", "--", "--path=/etc"]);
        assert!(cli_args("pes_standards_show", &json!({})).is_none());
        assert!(cli_args("rm_rf", &json!({})).is_none());
    }

    #[test]
    fn unknown_method_is_an_error() {
        let r = handle(&json!({"jsonrpc":"2.0","id":2,"method":"nope"}), Path::new("pes")).unwrap();
        assert_eq!(r["error"]["code"], -32601);
    }
}
