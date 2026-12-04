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
    packs: Vec<PackInfo>,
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

/// A content pack loaded on top of the catalogue.
#[derive(Debug, Clone)]
pub struct PackInfo {
    pub name: String,
    pub description: String,
    pub path: String,
    pub files: usize,
}

/// Directories to load as packs: every entry of `PES_PACKS` (platform path-list syntax), then every
/// sub-directory of `~/.pes/packs/`. Packs are private extensions kept outside this repository.
pub fn pack_dirs() -> Vec<std::path::PathBuf> {
    let mut dirs: Vec<std::path::PathBuf> = std::env::var_os("PES_PACKS").map(|v| std::env::split_paths(&v).collect()).unwrap_or_default();
    let home = std::env::var_os("USERPROFILE").or_else(|| std::env::var_os("HOME"));
    if let Some(home) = home {
        let default = Path::new(&home).join(".pes").join("packs");
        if let Ok(entries) = std::fs::read_dir(default) {
            let mut found: Vec<_> = entries.filter_map(std::result::Result::ok).map(|e| e.path()).filter(|p| p.is_dir()).collect();
            found.sort();
            dirs.extend(found);
        }
    }
    dirs.retain(|d| !d.as_os_str().is_empty());
    dirs
}

impl Bundle {
    pub fn packs(&self) -> &[PackInfo] {
        &self.packs
    }

    /// Layer a pack (a directory shaped like this repository: `standards/`, `profiles/`, `plugins/`,
    /// `skills/`, `instructions/`, `evals/`) on top of the content. A pack may add files but never
    /// replace existing ones, so it cannot silently weaken a standard; the one exception is
    /// `skills/external.toml`, whose entries are appended.
    pub fn add_pack(&mut self, root: &Path) -> Result<()> {
        if !root.is_dir() {
            return Err(PesError::msg(format!("pack directory not found: {}", root.display())));
        }
        let meta = std::fs::read_to_string(root.join("pack.toml")).ok().and_then(|t| t.parse::<toml::Table>().ok());
        let field = |k: &str| meta.as_ref().and_then(|m| m.get(k)).and_then(|v| v.as_str()).map(str::to_string);
        let name = field("name").unwrap_or_else(|| root.file_name().map_or_else(|| "pack".into(), |n| n.to_string_lossy().into_owned()));
        let mut added = 0;
        for r in ROOTS {
            let base = root.join(r);
            if !base.is_dir() {
                continue;
            }
            for entry in walkdir::WalkDir::new(&base).into_iter().filter_map(|e| e.ok()).filter(|e| e.file_type().is_file()) {
                let rel = entry.path().strip_prefix(root).map_err(|e| PesError::msg(e.to_string()))?.to_string_lossy().replace('\\', "/");
                let bytes = std::fs::read(entry.path()).map_err(|e| PesError::io(entry.path().display().to_string(), e))?;
                let bytes = normalize_newlines(&bytes);
                if rel == "skills/external.toml" {
                    if let Some(existing) = self.files.get_mut(&rel) {
                        existing.push(b'\n');
                        existing.extend_from_slice(&bytes);
                        added += 1;
                        continue;
                    }
                }
                if self.files.contains_key(&rel) {
                    return Err(PesError::msg(format!(
                        "pack '{name}' redefines {rel}: packs can add content but not replace the catalogue's"
                    )));
                }
                self.files.insert(rel, bytes);
                added += 1;
            }
        }
        self.packs.push(PackInfo {
            name,
            description: field("description").unwrap_or_default(),
            path: root.display().to_string(),
            files: added,
        });
        Ok(())
    }

    /// Catalogue (embedded, or `PES_HOME`) plus every configured pack.
    pub fn load_with_packs() -> Result<Self> {
        let mut bundle = Self::load()?;
        for dir in pack_dirs() {
            bundle.add_pack(&dir)?;
        }
        Ok(bundle)
    }
}

#[cfg(test)]
mod pack_tests {
    use super::*;

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn a_pack_adds_files_but_cannot_replace_existing_ones() {
        let pack = tempfile::tempdir().unwrap();
        write(pack.path(), "pack.toml", "name = \"team\"\ndescription = \"team rules\"\n");
        write(pack.path(), "profiles/team.toml", "id = \"team\"\n");
        let mut bundle = Bundle::default();
        bundle.insert("profiles/base.toml", b"id = \"base\"\n".to_vec());
        bundle.add_pack(pack.path()).unwrap();
        assert!(bundle.text("profiles/team.toml").is_some());
        assert_eq!(bundle.packs()[0].name, "team");

        let clash = tempfile::tempdir().unwrap();
        write(clash.path(), "profiles/base.toml", "id = \"hijacked\"\n");
        let err = bundle.add_pack(clash.path()).unwrap_err().to_string();
        assert!(err.contains("redefines profiles/base.toml"), "{err}");
        assert_eq!(bundle.text("profiles/base.toml"), Some("id = \"base\"\n"));
    }

    #[test]
    fn external_skill_manifests_are_appended() {
        let pack = tempfile::tempdir().unwrap();
        write(pack.path(), "skills/external.toml", "[[skill]]\nid = \"b\"\n");
        let mut bundle = Bundle::default();
        bundle.insert("skills/external.toml", b"[[skill]]\nid = \"a\"\n".to_vec());
        bundle.add_pack(pack.path()).unwrap();
        let text = bundle.text("skills/external.toml").unwrap();
        assert!(text.contains("id = \"a\"") && text.contains("id = \"b\""));
    }
}
