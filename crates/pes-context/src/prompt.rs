//! Cache-friendly prompt assembly. Layers are ordered from most to least stable so a provider's
//! prefix cache can hit; the hash of the stable prefix makes an accidental prefix change visible.
//! Sizes are bytes and lines: PES does not estimate tokens.

use pes_core::{PesError, Result, PES_DIR};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum LayerKind {
    /// Rarely changes: generated agent instructions (protocol, mandatory standards, skills index).
    Static,
    /// Changes with structure: repository map.
    SemiStatic,
    /// Changes every session: git state and recent commits.
    Dynamic,
    /// Changes every task: task context.
    Task,
}

#[derive(Debug, Clone, Serialize)]
pub struct Layer {
    pub kind: LayerKind,
    pub name: &'static str,
    pub content: String,
    pub bytes: usize,
    pub lines: usize,
}

impl Layer {
    pub fn new(kind: LayerKind, name: &'static str, content: String) -> Self {
        Layer { kind, name, bytes: content.len(), lines: content.lines().count(), content }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Prompt {
    pub layers: Vec<Layer>,
    /// SHA-256 over the static and semi-static layers: the cacheable prefix.
    pub prefix_hash: String,
}

pub fn assemble(layers: Vec<Layer>) -> Prompt {
    let mut h = Sha256::new();
    for l in layers.iter().filter(|l| matches!(l.kind, LayerKind::Static | LayerKind::SemiStatic)) {
        h.update(l.name.as_bytes());
        h.update(l.content.as_bytes());
    }
    let prefix_hash = h.finalize().iter().map(|b| format!("{b:02x}")).collect();
    Prompt { layers, prefix_hash }
}

impl Prompt {
    /// Full text with explicit layer boundaries (stable first).
    pub fn render(&self) -> String {
        let mut out = String::new();
        for l in &self.layers {
            out.push_str(&format!("<!-- pes-layer: {} ({:?}) -->\n{}\n\n", l.name, l.kind, l.content.trim_end()));
        }
        out
    }

    pub fn summary(&self) -> String {
        let mut s = String::new();
        for l in &self.layers {
            s.push_str(&format!(
                "  {:<22} {:<11} {:>7} bytes {:>5} lines\n",
                l.name,
                format!("{:?}", l.kind).to_lowercase(),
                l.bytes,
                l.lines
            ));
        }
        s.push_str(&format!("  prefix hash (static + semi-static): {}\n", &self.prefix_hash[..16]));
        s
    }
}

#[derive(Serialize, Deserialize)]
struct Stored {
    prefix_hash: String,
}

fn store(root: &Path) -> std::path::PathBuf {
    root.join(PES_DIR).join("prompt-prefix.json")
}

/// Compare with the last recorded prefix hash. Returns `Some(true)` when unchanged,
/// `Some(false)` when changed, `None` when nothing was recorded yet.
pub fn prefix_unchanged(root: &Path, current: &str) -> Option<bool> {
    let text = std::fs::read_to_string(store(root)).ok()?;
    let stored: Stored = serde_json::from_str(&text).ok()?;
    Some(stored.prefix_hash == current)
}

pub fn record_prefix(root: &Path, hash: &str) -> Result<()> {
    let p = store(root);
    if let Some(parent) = p.parent() {
        std::fs::create_dir_all(parent).map_err(|e| PesError::io(parent.display().to_string(), e))?;
    }
    let body = serde_json::to_string(&Stored { prefix_hash: hash.to_string() }).map_err(|e| PesError::msg(e.to_string()))?;
    std::fs::write(&p, body).map_err(|e| PesError::io(p.display().to_string(), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layers(task: &str, map: &str) -> Vec<Layer> {
        vec![
            Layer::new(LayerKind::Static, "instructions", "protocol".into()),
            Layer::new(LayerKind::SemiStatic, "repository-map", map.into()),
            Layer::new(LayerKind::Task, "task-context", task.into()),
        ]
    }

    #[test]
    fn task_changes_do_not_change_the_prefix_but_map_changes_do() {
        let a = assemble(layers("task one", "map"));
        let b = assemble(layers("a totally different task", "map"));
        let c = assemble(layers("task one", "map changed"));
        assert_eq!(a.prefix_hash, b.prefix_hash);
        assert_ne!(a.prefix_hash, c.prefix_hash);
    }

    #[test]
    fn prefix_tracking_round_trip() {
        let d = tempfile::tempdir().unwrap();
        assert_eq!(prefix_unchanged(d.path(), "h1"), None);
        record_prefix(d.path(), "h1").unwrap();
        assert_eq!(prefix_unchanged(d.path(), "h1"), Some(true));
        assert_eq!(prefix_unchanged(d.path(), "h2"), Some(false));
    }

    #[test]
    fn render_keeps_stable_layers_first() {
        let text = assemble(layers("t", "m")).render();
        assert!(text.find("instructions").unwrap() < text.find("task-context").unwrap());
    }
}
