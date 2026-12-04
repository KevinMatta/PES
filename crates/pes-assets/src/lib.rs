#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Read-only virtual file tree of PES content (standards, profiles, plugins, skills,
//! instruction fragments). Embedded in the binary; `PES_HOME` overrides it with a
//! directory on disk so content can be edited without rebuilding.

use include_dir::{include_dir, Dir};
use pes_core::{PesError, Result};
use std::collections::BTreeMap;
use std::path::Path;

static STANDARDS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../standards");
static PROFILES: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../profiles");
static PLUGINS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../plugins");
static SKILLS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../skills");
static INSTRUCTIONS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../instructions");
static EVALS: Dir = include_dir!("$CARGO_MANIFEST_DIR/../../evals");

const ROOTS: [&str; 6] = ["standards", "profiles", "plugins", "skills", "instructions", "evals"];

#[derive(Debug, Clone, Default)]
pub struct Bundle {
    files: BTreeMap<String, Vec<u8>>,
}

impl Bundle {
    /// Content compiled into the binary.
    pub fn embedded() -> Self {
        let mut b = Bundle::default();
        for (root, dir) in [
            ("standards", &STANDARDS),
            ("profiles", &PROFILES),
            ("plugins", &PLUGINS),
            ("skills", &SKILLS),
            ("instructions", &INSTRUCTIONS),
            ("evals", &EVALS),
        ] {
            b.add_embedded(root, dir);
        }
        b
    }

    fn add_embedded(&mut self, prefix: &str, dir: &Dir) {
        for f in dir.files() {
            let p = format!("{prefix}/{}", f.path().to_string_lossy().replace('\\', "/"));
            self.files.insert(p, normalize_newlines(f.contents()));
        }
        for d in dir.dirs() {
            self.add_embedded(prefix, d);
        }
    }

    /// Content from a repository checkout (root containing `standards/`, `plugins/`, …).
    pub fn from_dir(root: &Path) -> Result<Self> {
        let mut b = Bundle::default();
        for r in ROOTS {
            let base = root.join(r);
            if !base.is_dir() {
                continue;
            }
            for entry in walkdir::WalkDir::new(&base).into_iter().filter_map(|e| e.ok()) {
                if !entry.file_type().is_file() {
                    continue;
                }
                let rel = entry.path().strip_prefix(root).map_err(|e| PesError::msg(e.to_string()))?.to_string_lossy().replace('\\', "/");
                let bytes = std::fs::read(entry.path()).map_err(|e| PesError::io(entry.path().display().to_string(), e))?;
                b.files.insert(rel, normalize_newlines(&bytes));
            }
        }
        Ok(b)
    }

    /// `PES_HOME` if set, otherwise the embedded content.
    pub fn load() -> Result<Self> {
        match std::env::var_os("PES_HOME") {
            Some(home) => Self::from_dir(Path::new(&home)),
            None => Ok(Self::embedded()),
        }
    }

    pub fn insert(&mut self, path: impl Into<String>, bytes: Vec<u8>) {
        self.files.insert(path.into(), bytes);
    }

    pub fn get(&self, path: &str) -> Option<&[u8]> {
        self.files.get(path).map(|v| v.as_slice())
    }

    pub fn text(&self, path: &str) -> Option<&str> {
        self.get(path).and_then(|b| std::str::from_utf8(b).ok())
    }

    /// All `(path, bytes)` whose path starts with `prefix`.
    pub fn files_under<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = (&'a str, &'a [u8])> + 'a {
        self.files.iter().filter(move |(k, _)| k.starts_with(prefix)).map(|(k, v)| (k.as_str(), v.as_slice()))
    }

    /// Immediate child directory names under `prefix` (e.g. `plugins/` → `dotnet`, `angular`).
    pub fn child_dirs(&self, prefix: &str) -> Vec<String> {
        let prefix = if prefix.ends_with('/') { prefix.to_string() } else { format!("{prefix}/") };
        let mut out: Vec<String> = self
            .files
            .keys()
            .filter_map(|k| k.strip_prefix(&prefix))
            .filter_map(|rest| rest.split_once('/').map(|(d, _)| d.to_string()))
            .collect();
        out.sort();
        out.dedup();
        out
    }

    pub fn len(&self) -> usize {
        self.files.len()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }
}

/// Text files are stored with LF endings so parsing and generated output do not depend on how Git
/// checked the sources out (Windows `autocrlf`). Binary content (NUL bytes or invalid UTF-8) is untouched.
fn normalize_newlines(bytes: &[u8]) -> Vec<u8> {
    if !bytes.contains(&b'\r') || bytes.contains(&0) || std::str::from_utf8(bytes).is_err() {
        return bytes.to_vec();
    }
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\r' && bytes.get(i + 1) == Some(&b'\n') {
            i += 1;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

#[cfg(test)]
mod newline_tests {
    use super::normalize_newlines;

    #[test]
    fn crlf_becomes_lf_and_binary_is_untouched() {
        assert_eq!(normalize_newlines(b"a\r\nb\r\n"), b"a\nb\n");
        assert_eq!(normalize_newlines(b"a\rb"), b"a\rb");
        let binary = [0u8, b'\r', b'\n', 1];
        assert_eq!(normalize_newlines(&binary), binary);
    }
}
