#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Versioned updates for existing projects.
//!
//! `plan` computes the impact (standards added/removed/changed, plugin version moves,
//! migration steps) without touching anything. `apply` executes only what the plan showed.
//! Architectural decisions are never rewritten: exceptions are untouched, templates are
//! not re-applied, and migration steps are guarded so edited files are left alone.

use pes_assets::Bundle;
use pes_core::{Level, PesError, ProjectConfig, Result, Standard, PES_DIR};
use semver::Version;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

pub const LOCK_FILE: &str = "standards.lock.toml";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StandardsLock {
    #[serde(default)]
    pub standards: BTreeMap<String, LockedStandard>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LockedStandard {
    pub version: String,
    pub level: Level,
}

impl StandardsLock {
    pub fn snapshot(active: &[&Standard]) -> Self {
        StandardsLock {
            standards: active.iter().map(|s| (s.id.clone(), LockedStandard { version: s.version.clone(), level: s.level })).collect(),
        }
    }

    pub fn to_toml(&self) -> Result<String> {
        let header = "# Standards active for this project at the last create/update. Do not edit.\n";
        toml::to_string_pretty(self).map(|t| format!("{header}{t}")).map_err(|e| PesError::msg(e.to_string()))
    }

    pub fn read(root: &Path) -> Result<Option<Self>> {
        let path = root.join(PES_DIR).join(LOCK_FILE);
        match std::fs::read_to_string(&path) {
            Ok(t) => {
                toml::from_str(&t).map(Some).map_err(|e| PesError::invalid("standards lock", path.display().to_string(), e.to_string()))
            }
            Err(_) => Ok(None),
        }
    }

    pub fn write(&self, root: &Path) -> Result<()> {
        let path = root.join(PES_DIR).join(LOCK_FILE);
        std::fs::write(&path, self.to_toml()?).map_err(|e| PesError::io(path.display().to_string(), e))
    }
}

/// Versions the installed PES would bring a project to.
#[derive(Debug, Clone)]
pub struct Target {
    pub pes: String,
    pub standards: String,
    pub templates: String,
    pub agents: String,
    pub plugins: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct Change {
    pub id: String,
    pub name: String,
    pub from: Option<String>,
    pub to: Option<String>,
    pub level: Level,
    pub breaking: bool,
    pub note: String,
}

#[derive(Debug, Clone)]
pub struct PlannedMigration {
    pub plugin: String,
    pub part_dir: String,
    pub description: String,
    pub steps: Vec<Step>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum Step {
    /// Create the file only if it does not exist.
    WriteIfMissing { path: String, content: String },
    /// Replace exact text; skipped (and reported) when the text is not present.
    Replace { path: String, from: String, to: String },
    /// Delete the file only if it still contains `contains` (i.e. looks untouched).
    DeleteIfContains { path: String, contains: String },
}

#[derive(Debug, Deserialize)]
struct MigrationFile {
    from: String,
    to: String,
    description: String,
    #[serde(default, rename = "step")]
    steps: Vec<Step>,
}

#[derive(Debug, Clone, Default)]
pub struct UpdatePlan {
    pub added: Vec<Change>,
    pub removed: Vec<Change>,
    pub changed: Vec<Change>,
    pub version_moves: Vec<(String, String, String)>,
    pub migrations: Vec<PlannedMigration>,
    pub has_lock: bool,
}

impl UpdatePlan {
    pub fn breaking(&self) -> bool {
        self.added.iter().chain(&self.removed).chain(&self.changed).any(|c| c.breaking)
    }

    pub fn is_noop(&self) -> bool {
        self.added.is_empty()
            && self.removed.is_empty()
            && self.changed.is_empty()
            && self.version_moves.is_empty()
            && self.migrations.is_empty()
    }
}

fn major(v: &str) -> Option<u64> {
    Version::parse(v).ok().map(|v| v.major)
}

/// Impact of moving `config`'s project to the installed catalogue (`active` = standards
/// active now) and plugin versions.
pub fn plan(root: &Path, config: &ProjectConfig, active: &[&Standard], target: &Target, bundle: &Bundle) -> Result<UpdatePlan> {
    let mut plan = UpdatePlan::default();
    let lock = StandardsLock::read(root)?;
    plan.has_lock = lock.is_some();
    let old = lock.unwrap_or_default();
    let new = StandardsLock::snapshot(active);
    let names: BTreeMap<&str, &str> = active.iter().map(|s| (s.id.as_str(), s.name.as_str())).collect();

    for (id, n) in &new.standards {
        let name = names.get(id.as_str()).copied().unwrap_or("").to_string();
        match old.standards.get(id) {
            None => plan.added.push(Change {
                id: id.clone(),
                name,
                from: None,
                to: Some(n.version.clone()),
                level: n.level,
                breaking: n.level == Level::Mandatory,
                note: if n.level == Level::Mandatory { "new MANDATORY rule: existing code may now fail".into() } else { "new rule".into() },
            }),
            Some(o) if o.version != n.version || o.level != n.level => {
                let major_bump = major(&n.version) > major(&o.version);
                let raised = o.level != Level::Mandatory && n.level == Level::Mandatory;
                plan.changed.push(Change {
                    id: id.clone(),
                    name,
                    from: Some(o.version.clone()),
                    to: Some(n.version.clone()),
                    level: n.level,
                    breaking: major_bump || raised,
                    note: if raised {
                        "promoted to MANDATORY".into()
                    } else if major_bump {
                        "major revision".into()
                    } else {
                        "compatible revision".into()
                    },
                });
            }
            _ => {}
        }
    }
    for (id, o) in &old.standards {
        if !new.standards.contains_key(id) {
            plan.removed.push(Change {
                id: id.clone(),
                name: String::new(),
                from: Some(o.version.clone()),
                to: None,
                level: o.level,
                breaking: false,
                note: "no longer active for this project (removed or profile changed)".into(),
            });
        }
    }

    let cfg = &config.pes;
    for (label, from, to) in [
        ("pes", &cfg.version, &target.pes),
        ("standards", &cfg.standards_version, &target.standards),
        ("templates", &cfg.template_version, &target.templates),
        ("agents", &cfg.agents_version, &target.agents),
    ] {
        if from != to {
            plan.version_moves.push((label.to_string(), from.clone(), to.clone()));
        }
    }
    for (id, to) in &target.plugins {
        if let Some(from) = config.plugins.get(id) {
            if from != to {
                plan.version_moves.push((format!("plugin {id}"), from.clone(), to.clone()));
            }
        }
    }
    plan.migrations = collect_migrations(config, target, bundle)?;
    Ok(plan)
}

fn collect_migrations(config: &ProjectConfig, target: &Target, bundle: &Bundle) -> Result<Vec<PlannedMigration>> {
    let mut out = Vec::new();
    for part in &config.parts {
        let (Some(recorded), Some(latest)) = (config.plugins.get(&part.plugin), target.plugins.get(&part.plugin)) else { continue };
        let (Ok(rec), Ok(lat)) = (Version::parse(recorded), Version::parse(latest)) else { continue };
        let prefix = format!("plugins/{}/migrations/", part.plugin);
        let mut files: Vec<(&str, MigrationFile)> = Vec::new();
        for (path, bytes) in bundle.files_under(&prefix) {
            if !path.ends_with(".toml") {
                continue;
            }
            let text = std::str::from_utf8(bytes).map_err(|e| PesError::invalid("migration", path, e.to_string()))?;
            let m: MigrationFile = toml::from_str(text).map_err(|e| PesError::invalid("migration", path, e.to_string()))?;
            files.push((path, m));
        }
        files.sort_by_key(|(p, _)| *p);
        for (path, m) in files {
            let (Ok(from), Ok(to)) = (Version::parse(&m.from), Version::parse(&m.to)) else {
                return Err(PesError::invalid("migration", path, "from/to must be SemVer"));
            };
            if rec >= from && rec < to && to <= lat {
                out.push(PlannedMigration {
                    plugin: part.plugin.clone(),
                    part_dir: part.dir.clone(),
                    description: m.description,
                    steps: m.steps,
                });
            }
        }
    }
    Ok(out)
}

/// Outcome per executed step, for reporting.
#[derive(Debug, Clone)]
pub struct StepResult {
    pub description: String,
    pub applied: bool,
    pub note: String,
}

fn safe(root: &Path, dir: &str, rel: &str) -> Result<std::path::PathBuf> {
    if rel.contains("..") || Path::new(rel).is_absolute() {
        return Err(PesError::msg(format!("unsafe migration path '{rel}'")));
    }
    Ok(root.join(dir).join(rel))
}

/// Execute the plan: migration steps, then record new versions and the standards lock.
pub fn apply(root: &Path, config: &mut ProjectConfig, plan: &UpdatePlan, target: &Target, active: &[&Standard]) -> Result<Vec<StepResult>> {
    let mut results = Vec::new();
    for m in &plan.migrations {
        for step in &m.steps {
            results.push(run_step(root, &m.part_dir, &m.description, step)?);
        }
    }
    config.pes.version = target.pes.clone();
    config.pes.standards_version = target.standards.clone();
    config.pes.template_version = target.templates.clone();
    config.pes.agents_version = target.agents.clone();
    for (id, v) in &target.plugins {
        if config.plugins.contains_key(id) {
            config.plugins.insert(id.clone(), v.clone());
        }
    }
    let text = config.to_toml().map_err(|e| PesError::msg(e.to_string()))?;
    let cfg_path = root.join(PES_DIR).join("pes.toml");
    std::fs::write(&cfg_path, text).map_err(|e| PesError::io(cfg_path.display().to_string(), e))?;
    StandardsLock::snapshot(active).write(root)?;
    Ok(results)
}

fn run_step(root: &Path, dir: &str, desc: &str, step: &Step) -> Result<StepResult> {
    let ctx = |applied: bool, note: &str| StepResult { description: desc.to_string(), applied, note: note.to_string() };
    match step {
        Step::WriteIfMissing { path, content } => {
            let p = safe(root, dir, path)?;
            if p.exists() {
                return Ok(ctx(false, &format!("{path}: exists, left untouched")));
            }
            if let Some(parent) = p.parent() {
                std::fs::create_dir_all(parent).map_err(|e| PesError::io(parent.display().to_string(), e))?;
            }
            std::fs::write(&p, content).map_err(|e| PesError::io(p.display().to_string(), e))?;
            Ok(ctx(true, &format!("{path}: created")))
        }
        Step::Replace { path, from, to } => {
            let p = safe(root, dir, path)?;
            let Ok(text) = std::fs::read_to_string(&p) else { return Ok(ctx(false, &format!("{path}: missing"))) };
            if !text.contains(from.as_str()) {
                return Ok(ctx(false, &format!("{path}: expected text not found (file was customised), skipped")));
            }
            std::fs::write(&p, text.replacen(from.as_str(), to, 1)).map_err(|e| PesError::io(p.display().to_string(), e))?;
            Ok(ctx(true, &format!("{path}: updated")))
        }
        Step::DeleteIfContains { path, contains } => {
            let p = safe(root, dir, path)?;
            let Ok(text) = std::fs::read_to_string(&p) else { return Ok(ctx(false, &format!("{path}: missing"))) };
            if !text.contains(contains.as_str()) {
                return Ok(ctx(false, &format!("{path}: no longer matches the original, left untouched")));
            }
            std::fs::remove_file(&p).map_err(|e| PesError::io(p.display().to_string(), e))?;
            Ok(ctx(true, &format!("{path}: deleted")))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pes_core::{standard::Layer, Standard};

    fn std_(id: &str, version: &str, level: Level) -> Standard {
        Standard {
            id: id.into(),
            name: id.into(),
            category: "c".into(),
            level,
            layer: Layer::Static,
            summary: "s".into(),
            applies_to: vec!["*".into()],
            version: version.into(),
            tools: vec![],
            references: vec![],
            exceptions: None,
            manual_review_reason: None,
            body: String::new(),
            path: String::new(),
        }
    }

    fn config() -> ProjectConfig {
        ProjectConfig::parse(
            "[pes]\nversion=\"0.1.0\"\nstandards_version=\"0.1.0\"\ntemplate_version=\"0.1.0\"\nagents_version=\"0.1.0\"\n[project]\nname=\"x\"\nprofile=\"p\"\necosystems=[\"dotnet\"]\n",
        )
        .unwrap()
    }

    fn target() -> Target {
        Target {
            pes: "0.2.0".into(),
            standards: "0.2.0".into(),
            templates: "0.1.0".into(),
            agents: "0.1.0".into(),
            plugins: BTreeMap::new(),
        }
    }

    #[test]
    fn detects_added_changed_removed_and_breaking() {
        let d = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(d.path().join(PES_DIR)).unwrap();
        let old = [std_("A", "1.0.0", Level::Recommended), std_("B", "1.0.0", Level::Mandatory)];
        StandardsLock::snapshot(&old.iter().collect::<Vec<_>>()).write(d.path()).unwrap();
        let new = [std_("A", "1.0.0", Level::Mandatory), std_("C", "1.0.0", Level::Mandatory)];
        let refs: Vec<&Standard> = new.iter().collect();
        let p = plan(d.path(), &config(), &refs, &target(), &Bundle::default()).unwrap();
        assert_eq!(p.added.len(), 1);
        assert_eq!(p.removed.len(), 1);
        assert_eq!(p.changed.len(), 1, "A was promoted to mandatory");
        assert!(p.breaking());
        assert_eq!(p.version_moves.len(), 2, "pes and standards moved");
    }

    #[test]
    fn replace_step_skips_customised_files() {
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("f.txt"), "custom").unwrap();
        let r = run_step(d.path(), ".", "d", &Step::Replace { path: "f.txt".into(), from: "orig".into(), to: "new".into() }).unwrap();
        assert!(!r.applied);
        assert_eq!(std::fs::read_to_string(d.path().join("f.txt")).unwrap(), "custom");
    }

    #[test]
    fn rejects_path_traversal() {
        let d = tempfile::tempdir().unwrap();
        assert!(run_step(d.path(), ".", "d", &Step::WriteIfMissing { path: "../x".into(), content: "c".into() }).is_err());
    }
}
