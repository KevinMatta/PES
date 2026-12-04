//! Third-party skills: pinned, fetched on demand, never vendored.
//!
//! `skills/external.toml` lists upstream repositories with an exact commit. `install` fetches that
//! commit with a sparse, shallow git checkout and copies the skill directory into the project's
//! skill folders together with the upstream license. A marker file records what was installed so
//! `status` can tell "current", "outdated" and "not managed by PES" apart and never overwrites a
//! directory a human maintains.

use pes_assets::Bundle;
use pes_core::{PesError, Result};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::process::Command;

const MARKER: &str = ".pes-external.toml";

#[derive(Debug, Clone, Deserialize)]
pub struct ExternalSkill {
    pub id: String,
    pub repo: String,
    pub rev: String,
    pub path: String,
    pub license: String,
    pub purpose: String,
    pub applies_to: Vec<String>,
    /// Skill name inside the upstream `SKILL.md` when it differs from `id` (rewritten on install).
    pub upstream_name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Manifest {
    #[serde(default)]
    skill: Vec<ExternalSkill>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Installed {
    id: String,
    repo: String,
    rev: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Status {
    Missing,
    Current,
    Outdated(String),
    /// A directory with this name exists but PES did not install it.
    Unmanaged,
}

pub fn load(bundle: &Bundle) -> Result<Vec<ExternalSkill>> {
    let Some(text) = bundle.text("skills/external.toml") else { return Ok(Vec::new()) };
    let manifest: Manifest = toml::from_str(text).map_err(|e| PesError::invalid("external skills", "skills/external.toml", e))?;
    for s in &manifest.skill {
        let sha = s.rev.len() == 40 && s.rev.bytes().all(|b| b.is_ascii_hexdigit());
        if !sha || !s.repo.starts_with("https://") || s.path.starts_with('/') || s.path.contains("..") {
            return Err(PesError::invalid("external skill", &s.id, "needs an https repo, a 40-character commit and a relative path"));
        }
    }
    Ok(manifest.skill)
}

/// Skills relevant to a project: those that apply to one of its ecosystems or to every project.
pub fn applicable<'a>(all: &'a [ExternalSkill], ecosystems: &[String]) -> Vec<&'a ExternalSkill> {
    all.iter().filter(|s| s.applies_to.iter().any(|a| a == "*" || ecosystems.contains(a))).collect()
}

pub fn status(skill: &ExternalSkill, root: &Path, dirs: &[&str]) -> Status {
    let mut worst = Status::Current;
    for dir in dirs {
        let target = root.join(dir).join(&skill.id);
        if !target.exists() {
            return Status::Missing;
        }
        match std::fs::read_to_string(target.join(MARKER)).ok().and_then(|t| toml::from_str::<Installed>(&t).ok()) {
            None => return Status::Unmanaged,
            Some(i) if i.rev != skill.rev || i.repo != skill.repo => worst = Status::Outdated(i.rev),
            Some(_) => {}
        }
    }
    worst
}

/// Fetch the pinned commit and place the skill in every skill directory. `Unmanaged` directories
/// are skipped unless `force` is set. Returns the directories written.
pub fn install(skill: &ExternalSkill, root: &Path, dirs: &[&str], force: bool) -> Result<Vec<PathBuf>> {
    let wanted: Vec<&&str> = dirs.iter().filter(|d| force || status(skill, root, std::slice::from_ref(d)) != Status::Unmanaged).collect();
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let scratch = tempfile_dir()?;
    let result = fetch(skill, &scratch).and_then(|()| copy_into(skill, root, &scratch, &wanted));
    let _ = std::fs::remove_dir_all(&scratch);
    result
}

fn fetch(skill: &ExternalSkill, dir: &Path) -> Result<()> {
    let git = |args: &[&str]| -> Result<()> {
        let out = Command::new("git")
            .args(args)
            .current_dir(dir)
            .env("GIT_TERMINAL_PROMPT", "0")
            .output()
            .map_err(|e| PesError::msg(format!("cannot run git (needed to fetch {}): {e}", skill.id)))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(PesError::msg(format!("git {} failed for {}: {}", args.join(" "), skill.id, String::from_utf8_lossy(&out.stderr).trim())))
        }
    };
    git(&["init", "-q"])?;
    git(&["remote", "add", "origin", &skill.repo])?;
    git(&["sparse-checkout", "set", "--cone", &skill.path])?;
    git(&["fetch", "-q", "--depth", "1", "--filter=blob:none", "origin", &skill.rev])?;
    git(&["checkout", "-q", "FETCH_HEAD"])
}

fn copy_into(skill: &ExternalSkill, root: &Path, scratch: &Path, dirs: &[&&str]) -> Result<Vec<PathBuf>> {
    let source = scratch.join(&skill.path);
    if !source.join("SKILL.md").is_file() {
        return Err(PesError::msg(format!("{}: no SKILL.md at {} in {}@{}", skill.id, skill.path, skill.repo, skill.rev)));
    }
    let root_license = std::fs::read_dir(scratch)
        .map_err(|e| PesError::io(scratch.display().to_string(), e))?
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .find(|p| p.is_file() && p.file_name().is_some_and(|n| n.to_string_lossy().to_uppercase().starts_with("LICENSE")));
    let marker = toml::to_string(&Installed { id: skill.id.clone(), repo: skill.repo.clone(), rev: skill.rev.clone() })
        .map_err(|e| PesError::msg(e.to_string()))?;
    let mut written = Vec::new();
    for dir in dirs {
        let target = root.join(dir).join(&skill.id);
        if target.exists() {
            std::fs::remove_dir_all(&target).map_err(|e| PesError::io(target.display().to_string(), e))?;
        }
        copy_dir(&source, &target)?;
        if !target.join("LICENSE").exists() {
            if let Some(license) = &root_license {
                std::fs::copy(license, target.join("LICENSE")).map_err(|e| PesError::io(target.display().to_string(), e))?;
            }
        }
        if let Some(name) = &skill.upstream_name {
            rename_skill(&target.join("SKILL.md"), name, &skill.id)?;
        }
        std::fs::write(target.join(MARKER), &marker).map_err(|e| PesError::io(target.display().to_string(), e))?;
        written.push(target);
    }
    Ok(written)
}

fn rename_skill(skill_md: &Path, from: &str, to: &str) -> Result<()> {
    let text = std::fs::read_to_string(skill_md).map_err(|e| PesError::io(skill_md.display().to_string(), e))?;
    let from_line = format!("name: {from}");
    let renamed = text.replacen(&from_line, &format!("name: {to}"), 1);
    std::fs::write(skill_md, renamed).map_err(|e| PesError::io(skill_md.display().to_string(), e))
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    std::fs::create_dir_all(to).map_err(|e| PesError::io(to.display().to_string(), e))?;
    for entry in std::fs::read_dir(from).map_err(|e| PesError::io(from.display().to_string(), e))? {
        let entry = entry.map_err(|e| PesError::io(from.display().to_string(), e))?;
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if entry.file_name() == ".git" {
            continue;
        }
        if src.is_dir() {
            copy_dir(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst).map_err(|e| PesError::io(src.display().to_string(), e))?;
        }
    }
    Ok(())
}

fn tempfile_dir() -> Result<PathBuf> {
    let dir = std::env::temp_dir().join(format!(
        "pes-skill-{}-{}",
        std::process::id(),
        std::time::UNIX_EPOCH.elapsed().map_or(0, |d| d.as_nanos())
    ));
    std::fs::create_dir_all(&dir).map_err(|e| PesError::io(dir.display().to_string(), e))?;
    Ok(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bundle(text: &str) -> Bundle {
        let mut b = Bundle::default();
        b.insert("skills/external.toml", text.as_bytes().to_vec());
        b
    }

    const GOOD: &str = r#"
[[skill]]
id = "a"
repo = "https://example.com/a"
rev = "0123456789abcdef0123456789abcdef01234567"
path = "skills/a"
license = "MIT"
purpose = "x"
applies_to = ["react"]
"#;

    #[test]
    fn rejects_floating_revisions() {
        let bad = GOOD.replace("0123456789abcdef0123456789abcdef01234567", "main");
        assert!(load(&bundle(&bad)).is_err());
    }

    #[test]
    fn selects_by_ecosystem_and_wildcard() {
        let all = load(&bundle(GOOD)).unwrap();
        assert_eq!(applicable(&all, &["react".into()]).len(), 1);
        assert!(applicable(&all, &["rust".into()]).is_empty());
    }

    #[test]
    fn status_distinguishes_missing_managed_and_unmanaged() {
        let all = load(&bundle(GOOD)).unwrap();
        let root = tempfile::tempdir().unwrap();
        let dirs = [".agents/skills"];
        assert_eq!(status(&all[0], root.path(), &dirs), Status::Missing);
        let dir = root.path().join(".agents/skills/a");
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(status(&all[0], root.path(), &dirs), Status::Unmanaged);
        std::fs::write(dir.join(MARKER), "id = \"a\"\nrepo = \"https://example.com/a\"\nrev = \"old\"\n").unwrap();
        assert_eq!(status(&all[0], root.path(), &dirs), Status::Outdated("old".into()));
    }
}
