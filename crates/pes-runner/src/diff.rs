//! Diff review: heuristics over a change set that a reviewer (human or agent) should look at
//! before integration. Pure functions over `Change` so they are testable without git.

use pes_core::{PesError, Result};
use std::path::Path;
use std::process::Command;

#[derive(Debug, Clone)]
pub struct Change {
    pub path: String,
    pub added: usize,
    pub deleted: usize,
    /// `A`, `M`, `D`, `R` or `?` (untracked).
    pub status: char,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Note {
    /// `true` blocks the gate; `false` is a prompt for the reviewer.
    pub blocking: bool,
    pub standard: &'static str,
    pub message: String,
}

const MANIFESTS: [&str; 9] = [
    "package.json",
    ".csproj",
    "Directory.Packages.props",
    "Cargo.toml",
    "pyproject.toml",
    "go.mod",
    "pom.xml",
    "requirements.txt",
    "package-lock.json",
];
const SOURCE_EXT: [&str; 9] = ["cs", "ts", "tsx", "js", "rs", "py", "go", "java", "vue"];

fn is_test(path: &str) -> bool {
    let p = path.to_lowercase();
    p.contains(".spec.")
        || p.contains(".test.")
        || p.contains("/tests/")
        || p.starts_with("tests/")
        || p.contains("/test/")
        || p.ends_with("tests.cs")
        || p.contains("_test.")
        || p.contains("test_")
}

fn is_source(path: &str) -> bool {
    !is_test(path) && path.rsplit('.').next().is_some_and(|e| SOURCE_EXT.contains(&e)) && !path.starts_with(".pes/")
}

fn is_generated(path: &str) -> bool {
    matches!(path, "AGENTS.md" | "CLAUDE.md" | ".cursor/rules/pes.mdc" | ".github/copilot-instructions.md")
        || path.starts_with(".agents/skills/")
        || path.starts_with(".claude/skills/")
}

/// Review heuristics. `max_lines` is the size above which a diff should be split.
pub fn review(changes: &[Change], max_lines: usize) -> Vec<Note> {
    let mut notes = Vec::new();
    let live: Vec<&Change> = changes.iter().filter(|c| c.status != 'D').collect();
    let src: Vec<&&Change> = live.iter().filter(|c| is_source(&c.path)).collect();
    let tests = live.iter().filter(|c| is_test(&c.path)).count();
    if !src.is_empty() && tests == 0 {
        notes.push(Note {
            blocking: false,
            standard: "PES-TEST-004",
            message: format!(
                "{} source file(s) changed but no test file changed; every bug fix and behaviour change needs a test",
                src.len()
            ),
        });
    }
    for c in &live {
        let base = c.path.rsplit('/').next().unwrap_or(&c.path);
        if MANIFESTS.iter().any(|m| base == *m || base.ends_with(m)) && c.added > 0 {
            notes.push(Note {
                blocking: false,
                standard: "PES-DEP-001",
                message: format!("{} changed: confirm any new dependency is justified and pinned", c.path),
            });
        }
    }
    if changes.iter().any(|c| c.path == ".pes/exceptions.toml") {
        notes.push(Note {
            blocking: false,
            standard: "PES-GOV-002",
            message: "exceptions.toml changed: review each new exception's reason (and ADR) before accepting".into(),
        });
    }
    let generated: Vec<&str> = live.iter().filter(|c| is_generated(&c.path)).map(|c| c.path.as_str()).collect();
    let notes_changed = changes.iter().any(|c| c.path == ".pes/instructions/project.md" || c.path == ".pes/pes.toml");
    if !generated.is_empty() && !notes_changed {
        notes.push(Note {
            blocking: false,
            standard: "PES-GOV-003",
            message: format!(
                "generated instruction files changed without a source change ({}); edit .pes/instructions/project.md and run `pes sync`",
                generated.join(", ")
            ),
        });
    }
    let total: usize = changes.iter().map(|c| c.added + c.deleted).sum();
    if total > max_lines {
        notes.push(Note {
            blocking: false,
            standard: "PES-CLEAN-003",
            message: format!("{total} changed lines (limit {max_lines}): consider splitting into reviewable changes"),
        });
    }
    notes
}

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let out = Command::new("git").args(args).current_dir(root).output().map_err(|e| PesError::msg(format!("cannot run git: {e}")))?;
    if !out.status.success() {
        return Err(PesError::msg(format!("git {} failed: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim())));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Changes of the working tree relative to `base` (tracked changes plus untracked files).
pub fn git_changes(root: &Path, base: &str) -> Result<Vec<Change>> {
    let numstat = git(root, &["diff", "--numstat", base])?;
    let names = git(root, &["diff", "--name-status", base])?;
    let status: std::collections::BTreeMap<String, char> = names
        .lines()
        .filter_map(|l| {
            let mut it = l.split('\t');
            let s = it.next()?.chars().next()?;
            let p = it.next_back()?.to_string();
            Some((p, s))
        })
        .collect();
    let mut out: Vec<Change> = numstat
        .lines()
        .filter_map(|l| {
            let mut it = l.split('\t');
            let added = it.next()?.parse().unwrap_or(0);
            let deleted = it.next()?.parse().unwrap_or(0);
            let path = it.next_back()?.to_string();
            let status = status.get(&path).copied().unwrap_or('M');
            Some(Change { path, added, deleted, status })
        })
        .collect();
    for p in git(root, &["ls-files", "--others", "--exclude-standard"])?.lines() {
        let lines = std::fs::read_to_string(root.join(p)).map(|t| t.lines().count()).unwrap_or(0);
        out.push(Change { path: p.to_string(), added: lines, deleted: 0, status: '?' });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(path: &str, added: usize) -> Change {
        Change { path: path.into(), added, deleted: 0, status: 'M' }
    }

    #[test]
    fn flags_source_without_tests() {
        let notes = review(&[c("src/Billing/Invoice.cs", 10)], 600);
        assert!(notes.iter().any(|n| n.standard == "PES-TEST-004"));
        let ok = review(&[c("src/Billing/Invoice.cs", 10), c("tests/InvoiceTests.cs", 20)], 600);
        assert!(!ok.iter().any(|n| n.standard == "PES-TEST-004"));
    }

    #[test]
    fn flags_dependency_exception_and_generated_changes() {
        let notes = review(&[c("package.json", 2), c(".pes/exceptions.toml", 4), c("AGENTS.md", 3)], 600);
        let ids: Vec<&str> = notes.iter().map(|n| n.standard).collect();
        assert!(ids.contains(&"PES-DEP-001") && ids.contains(&"PES-GOV-002") && ids.contains(&"PES-GOV-003"));
        let fine = review(&[c("AGENTS.md", 3), c(".pes/instructions/project.md", 1)], 600);
        assert!(!fine.iter().any(|n| n.standard == "PES-GOV-003"));
    }

    #[test]
    fn flags_oversized_diffs() {
        assert!(review(&[c("a.cs", 500), c("b.cs", 500)], 600).iter().any(|n| n.standard == "PES-CLEAN-003"));
    }
}
