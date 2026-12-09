#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Ecosystem plugin contract. A plugin is a declarative directory:
//!
//! ```text
//! plugins/<id>/
//!   plugin.toml     manifest: id, version, tools, stacks
//!   checks.toml     standard-id -> executable check
//!   templates/...   project templates (base/, profile-<id>/, arch-<id>/ overlays)
//!   instructions/   Markdown fragments merged into the generated agent instructions
//! ```

pub mod profiles;

use pes_assets::Bundle;
use pes_core::{Level, PesError, Profile, Result, Severity};
use pes_standards::Registry;
use serde::Deserialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Deserialize)]
pub struct Manifest {
    pub id: String,
    pub name: String,
    pub version: String,
    /// `backend`, `frontend`, `infra`, `mobile`.
    pub kind: String,
    #[serde(default)]
    pub languages: Vec<String>,
    /// Tags that activate standards via `applies_to` (the plugin id is always a tag).
    #[serde(default)]
    pub tags: Vec<String>,
    /// Globs of marker files (e.g. `**/*.csproj`) used by `pes adopt` to find this ecosystem
    /// in an existing repository. Earlier entries are more specific; the shallowest match wins.
    #[serde(default)]
    pub detect: Vec<String>,
    #[serde(default, rename = "tool")]
    pub tools: Vec<ToolReq>,
    #[serde(default, rename = "stack")]
    pub stacks: Vec<Stack>,
}

/// An external tool the plugin's checks or templates rely on.
#[derive(Debug, Clone, Deserialize)]
pub struct ToolReq {
    /// Executable name (`dotnet`, `node`, `npx`).
    pub name: String,
    /// Arguments that print the version (default `--version`).
    #[serde(default = "default_version_args")]
    pub version_args: Vec<String>,
    /// Minimum major version, if relevant.
    #[serde(default)]
    pub min_major: Option<u64>,
    pub purpose: String,
    #[serde(default)]
    pub install_hint: Option<String>,
}

fn default_version_args() -> Vec<String> {
    vec!["--version".into()]
}

#[derive(Debug, Clone, Deserialize)]
pub struct Stack {
    pub id: String,
    pub description: String,
    /// Template directory inside the plugin.
    pub template: String,
    pub default_profile: String,
    /// Profiles this stack can be generated with.
    pub profiles: Vec<String>,
    #[serde(default)]
    pub architectures: Vec<String>,
    /// Commands run right after generation, inside the part (e.g. `npm install` to create the
    /// lockfile). Skipped with a notice if the tool is missing; `--no-setup` disables them.
    #[serde(default)]
    pub setup: Vec<Vec<String>>,
    /// Commands run (in order, inside the generated part) to prove the project builds and passes.
    #[serde(default)]
    pub verify: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// Cheap; runs during development.
    #[default]
    Fast,
    /// Expensive (build, full tests); runs before integration.
    Full,
}

fn default_severity() -> Severity {
    Severity::Error
}

#[derive(Debug, Clone, Deserialize)]
pub struct CheckDef {
    pub id: String,
    pub standard: String,
    #[serde(default = "default_severity")]
    pub severity: Severity,
    #[serde(default)]
    pub phase: Phase,
    /// Message shown on failure; written so an agent knows what to change.
    pub message: String,
    #[serde(default)]
    pub fix: Option<String>,
    /// Only run for these profiles (empty = all).
    #[serde(default)]
    pub profiles: Vec<String>,
    #[serde(flatten)]
    pub kind: CheckKind,
}

/// What a check does. Paths/globs are relative to the plugin's part directory.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CheckKind {
    /// At least one of `paths` must exist.
    FileExists { paths: Vec<String> },
    /// At least one file matches `glob`, and every match contains `pattern` (regex).
    /// With `any`, one match containing it is enough.
    FileContains {
        glob: String,
        pattern: String,
        #[serde(default)]
        any: bool,
    },
    /// No file matching `glob` (minus `exclude`) may match `pattern` (regex).
    /// With `code_only`, string contents, comments and Rust test items are ignored.
    ForbidPattern {
        glob: String,
        pattern: String,
        #[serde(default)]
        exclude: Vec<String>,
        #[serde(default)]
        code_only: bool,
    },
    /// Every file matching `features` belongs to a flow in `flows/`, and FEATURES.md matches them.
    FeatureMap { features: String },
    /// No C# file matching `glob` (minus `exclude`) may contain comments other than `// why:`.
    NoComments {
        glob: String,
        #[serde(default)]
        exclude: Vec<String>,
    },
    /// No file matching `glob` may exceed `max` lines.
    MaxLines {
        glob: String,
        max: usize,
        #[serde(default)]
        exclude: Vec<String>,
    },
    /// Run an external command; non-zero exit fails the check. Skipped if `tool` is missing.
    Command {
        run: Vec<String>,
        tool: String,
        #[serde(default)]
        cwd: Option<String>,
        /// Seconds before the command is killed (default 600).
        #[serde(default)]
        timeout_secs: Option<u64>,
    },
    /// Built-in: secret scanning over text files.
    NoSecrets,
    /// Built-in: generated agent instruction files match the canonical source.
    InstructionsSync,
    /// Built-in: `.pes/pes.toml` is present and consistent with the installed PES.
    LockValid,
    /// Built-in: README + docs/adr directory exist (documentation baseline).
    DocsBaseline,
}

#[derive(Debug, Clone)]
pub struct Plugin {
    pub manifest: Manifest,
    pub checks: Vec<CheckDef>,
    /// Root path inside the bundle (`plugins/<id>`).
    pub root: String,
}

#[derive(Debug, Deserialize)]
struct ChecksFile {
    #[serde(default, rename = "check")]
    checks: Vec<CheckDef>,
}

impl Plugin {
    pub fn load(bundle: &Bundle, id: &str) -> Result<Self> {
        let root = format!("plugins/{id}");
        let mpath = format!("{root}/plugin.toml");
        let text = bundle.text(&mpath).ok_or_else(|| PesError::invalid("plugin", &mpath, "plugin.toml not found"))?;
        let manifest: Manifest = toml::from_str(text).map_err(|e| PesError::invalid("plugin", &mpath, e.to_string()))?;
        if manifest.id != id {
            return Err(PesError::invalid("plugin", &mpath, "manifest id differs from directory name"));
        }
        // `checks.d/` lets a pack add rules to a stack it does not own.
        let extra = format!("{root}/checks.d/");
        let mut files = vec![format!("{root}/checks.toml")];
        files.extend(bundle.files_under(&extra).map(|(path, _)| path.to_string()).filter(|path| path.ends_with(".toml")));
        let mut checks: Vec<CheckDef> = Vec::new();
        for path in files {
            let Some(text) = bundle.text(&path) else { continue };
            let file: ChecksFile = toml::from_str(text).map_err(|e| PesError::invalid("checks", &path, e.to_string()))?;
            for check in file.checks {
                if checks.iter().any(|known| known.id == check.id) {
                    return Err(PesError::invalid("checks", &path, format!("check '{}' already exists", check.id)));
                }
                checks.push(check);
            }
        }
        Ok(Plugin { manifest, checks, root })
    }

    pub fn stack(&self, id: &str) -> Option<&Stack> {
        self.manifest.stacks.iter().find(|s| s.id == id)
    }

    /// Tags this plugin contributes for standard applicability.
    pub fn tags(&self) -> Vec<String> {
        let mut t = self.manifest.tags.clone();
        t.push(self.manifest.id.clone());
        t.push(self.manifest.kind.clone());
        t
    }
}

/// All plugins in a bundle, keyed by id.
#[derive(Debug, Clone, Default)]
pub struct Plugins {
    map: BTreeMap<String, Plugin>,
}

impl Plugins {
    pub fn load_all(bundle: &Bundle) -> Result<Self> {
        let mut map = BTreeMap::new();
        for id in bundle.child_dirs("plugins") {
            // A directory without a manifest is not a plugin (e.g. work in progress); skip it.
            if bundle.text(&format!("plugins/{id}/plugin.toml")).is_none() {
                continue;
            }
            let p = Plugin::load(bundle, &id)?;
            map.insert(id, p);
        }
        Ok(Plugins { map })
    }

    pub fn get(&self, id: &str) -> Option<&Plugin> {
        self.map.get(id)
    }

    pub fn all(&self) -> impl Iterator<Item = &Plugin> {
        self.map.values()
    }

    /// Plugin that provides the given stack id.
    pub fn find_stack(&self, stack: &str) -> Option<(&Plugin, &Stack)> {
        self.map.values().find_map(|p| p.stack(stack).map(|s| (p, s)))
    }

    /// Cross-check the registry against plugin checks. Returns every problem found.
    pub fn validate_against(&self, registry: &Registry) -> Vec<String> {
        let mut problems = Vec::new();
        let mut seen = BTreeMap::new();
        for p in self.map.values() {
            for c in &p.checks {
                if registry.get(&c.standard).is_none() {
                    problems.push(format!("check {} references unknown standard {}", c.id, c.standard));
                }
                if let Some(prev) = seen.insert(c.id.clone(), p.manifest.id.clone()) {
                    problems.push(format!("duplicate check id {} (plugins {} and {})", c.id, prev, p.manifest.id));
                }
                if c.message.trim().is_empty() {
                    problems.push(format!("check {} has an empty message", c.id));
                }
                if registry.get(&c.standard).map(|s| s.level) == Some(Level::Mandatory) && c.fix.is_none() {
                    problems.push(format!("check {} guards a mandatory standard and needs a `fix` hint", c.id));
                }
                if let CheckKind::FileContains { pattern, .. } | CheckKind::ForbidPattern { pattern, .. } = &c.kind {
                    if pes_regex_invalid(pattern) {
                        problems.push(format!("check {} has an invalid regex", c.id));
                    }
                }
            }
        }
        for s in registry.all().filter(|s| s.level == Level::Mandatory) {
            let covered = self.map.values().any(|p| p.checks.iter().any(|c| c.standard == s.id));
            if !covered && s.manual_review_reason.is_none() {
                problems.push(format!("{} is MANDATORY but has no executable check and no `manual_review_reason`", s.id));
            }
        }
        problems
    }
}

fn pes_regex_invalid(pattern: &str) -> bool {
    regex::Regex::new(pattern).is_err()
}

/// Standards active for a project: applies_to matches the tags, minus profile exclusions;
/// contextual standards only when the profile opts in.
pub fn active_standards<'a>(registry: &'a Registry, profile: &Profile, tags: &[String]) -> Vec<&'a pes_core::Standard> {
    let mut tags = tags.to_vec();
    tags.extend(profile.tags.iter().cloned());
    registry
        .all()
        .filter(|s| s.applies_to_any(&tags))
        .filter(|s| !profile.exclude_standards.contains(&s.id))
        .filter(|s| profile.include_categories.iter().any(|c| c == "*" || *c == s.category) || profile.include_categories.is_empty())
        .filter(|s| !profile.exclude_categories.contains(&s.category))
        .filter(|s| s.level != Level::Contextual || profile.include_standards.contains(&s.id))
        .collect()
}

/// An ecosystem found in an existing repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detected {
    pub plugin: String,
    /// Directory relative to the repository root (`.` for the root).
    pub dir: String,
    /// The marker file that matched.
    pub marker: String,
}

impl Plugins {
    /// Find ecosystems in `files` (root-relative paths) using each plugin's `detect` globs.
    /// For each plugin the first glob with matches wins and the shallowest match is used.
    pub fn detect(&self, files: &[String]) -> Vec<Detected> {
        let mut found = Vec::new();
        for p in self.all() {
            for pattern in &p.manifest.detect {
                let Ok(glob) = globset::Glob::new(pattern) else { continue };
                let matcher = glob.compile_matcher();
                let best = files.iter().filter(|f| matcher.is_match(f.as_str())).min_by_key(|f| (f.matches('/').count(), f.len()));
                if let Some(m) = best {
                    let dir = m.rsplit_once('/').map(|(d, _)| d.to_string()).unwrap_or_else(|| ".".into());
                    found.push(Detected { plugin: p.manifest.id.clone(), dir, marker: m.clone() });
                    break;
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod detect_tests {
    use super::*;

    #[test]
    fn detects_shallowest_marker_per_plugin() {
        let toml = r#"
id = "x"
name = "X"
version = "0.1.0"
kind = "backend"
detect = ["**/*.slnx", "**/*.csproj"]
"#;
        let manifest: Manifest = toml::from_str(toml).unwrap();
        let mut b = Bundle::default();
        b.insert("plugins/x/plugin.toml", toml.as_bytes().to_vec());
        let plugins = Plugins::load_all(&b).unwrap();
        assert_eq!(manifest.id, "x");
        let files: Vec<String> = ["src/a/A.csproj", "backend/App.slnx", "backend/src/B.csproj"].map(String::from).to_vec();
        let d = plugins.detect(&files);
        assert_eq!(d.len(), 1);
        assert_eq!(d[0].dir, "backend");
        assert_eq!(d[0].marker, "backend/App.slnx");
        assert!(plugins.detect(&["README.md".to_string()]).is_empty());
    }
}
