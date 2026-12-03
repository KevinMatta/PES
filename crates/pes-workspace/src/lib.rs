#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Multi-repository workspaces: which repositories make up a product, how they depend on each
//! other, and how a task spanning several of them is planned (affected repos, order, branches,
//! git worktrees). No branching model is imposed: branch names are an input, and a task can
//! reuse the branch each repository is already on.

use pes_core::fs::{slugify, today};
use pes_core::{PesError, Result};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const FILE: &str = "pes-workspace.toml";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Workspace {
    pub workspace: Meta,
    #[serde(default, rename = "repo")]
    pub repos: Vec<Repo>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Meta {
    pub name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Repo {
    pub name: String,
    /// Relative to the workspace file.
    pub path: String,
    #[serde(default)]
    pub role: String,
    /// Repos this one consumes (a change in a dependency may require a change here).
    #[serde(default)]
    pub depends_on: Vec<String>,
    /// Contract files owned by this repo, relative to the repo (OpenAPI, schemas, protobuf).
    #[serde(default)]
    pub contracts: Vec<String>,
}

impl Workspace {
    pub fn load(dir: &Path) -> Result<Self> {
        let path = dir.join(FILE);
        let text = std::fs::read_to_string(&path)
            .map_err(|_| PesError::msg(format!("{} not found (run `pes workspace init`)", path.display())))?;
        let ws: Workspace = toml::from_str(&text).map_err(|e| PesError::invalid("workspace", path.display().to_string(), e.to_string()))?;
        ws.check()?;
        Ok(ws)
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        let path = dir.join(FILE);
        let text = toml::to_string_pretty(self).map_err(|e| PesError::msg(e.to_string()))?;
        std::fs::write(&path, text).map_err(|e| PesError::io(path.display().to_string(), e))
    }

    /// Structural validation: unique names, known dependencies, no cycles.
    pub fn check(&self) -> Result<()> {
        let names: BTreeSet<&str> = self.repos.iter().map(|r| r.name.as_str()).collect();
        if names.len() != self.repos.len() {
            return Err(PesError::msg("workspace has duplicate repo names"));
        }
        for r in &self.repos {
            for d in &r.depends_on {
                if !names.contains(d.as_str()) {
                    return Err(PesError::msg(format!("repo '{}' depends on unknown repo '{d}'", r.name)));
                }
            }
        }
        self.order().map(|_| ())
    }

    /// Dependencies first (a repo appears after everything it depends on).
    pub fn order(&self) -> Result<Vec<&Repo>> {
        let mut done: Vec<&Repo> = Vec::new();
        let mut remaining: Vec<&Repo> = self.repos.iter().collect();
        while !remaining.is_empty() {
            let ready: Vec<&Repo> =
                remaining.iter().copied().filter(|r| r.depends_on.iter().all(|d| done.iter().any(|x| &x.name == d))).collect();
            if ready.is_empty() {
                let stuck: Vec<&str> = remaining.iter().map(|r| r.name.as_str()).collect();
                return Err(PesError::msg(format!("dependency cycle between repos: {}", stuck.join(", "))));
            }
            for r in &ready {
                done.push(r);
            }
            remaining.retain(|r| !ready.iter().any(|x| x.name == r.name));
        }
        Ok(done)
    }

    /// Repos that must be considered when `changed` repos change: the repos themselves plus
    /// everything that (transitively) depends on them.
    pub fn affected(&self, changed: &[String]) -> Vec<String> {
        let mut set: BTreeSet<String> = changed.iter().cloned().collect();
        loop {
            let before = set.len();
            for r in &self.repos {
                if r.depends_on.iter().any(|d| set.contains(d)) {
                    set.insert(r.name.clone());
                }
            }
            if set.len() == before {
                break;
            }
        }
        set.into_iter().collect()
    }
}

/// Repositories found one level below `dir` (a `.git` entry or a PES project).
pub fn discover(dir: &Path) -> Vec<Repo> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir(dir) else { return out };
    for e in rd.filter_map(|e| e.ok()) {
        let p = e.path();
        if !p.is_dir() {
            continue;
        }
        let name = e.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "tasks" || name == "node_modules" {
            continue;
        }
        if p.join(".git").exists() || p.join(".pes").join("pes.toml").exists() {
            out.push(Repo { name: name.clone(), path: name, role: String::new(), depends_on: vec![], contracts: vec![] });
        }
    }
    out.sort_by(|a, b| a.name.cmp(&b.name));
    out
}

fn git(dir: &Path, args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).current_dir(dir).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string())
}

#[derive(Debug, Clone, Serialize)]
pub struct RepoStatus {
    pub name: String,
    pub exists: bool,
    pub branch: Option<String>,
    pub dirty: Option<usize>,
    pub pes_project: bool,
}

pub fn status(root: &Path, ws: &Workspace) -> Vec<RepoStatus> {
    ws.repos
        .iter()
        .map(|r| {
            let dir = root.join(&r.path);
            let exists = dir.is_dir();
            RepoStatus {
                name: r.name.clone(),
                exists,
                branch: if exists { git(&dir, &["rev-parse", "--abbrev-ref", "HEAD"]) } else { None },
                dirty: if exists { git(&dir, &["status", "--porcelain"]).map(|s| s.lines().count()) } else { None },
                pes_project: dir.join(".pes").join("pes.toml").exists(),
            }
        })
        .collect()
}

#[derive(Debug, Clone, Serialize)]
pub struct TaskPlan {
    pub number: usize,
    pub slug: String,
    pub title: String,
    /// Repos to touch, dependencies first.
    pub repos: Vec<String>,
    /// Branch per repo; `None` = keep the branch the repo is on.
    pub branch: Option<String>,
    pub contracts: Vec<String>,
}

fn next_task_number(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_string_lossy().split('-').next().and_then(|n| n.parse::<usize>().ok()))
        .max()
        .unwrap_or(0)
        + 1
}

/// Plan a task. `repos` are the directly affected repos (default: none, which is an error);
/// dependents are added automatically when `include_dependents` is set.
pub fn plan_task(
    root: &Path,
    ws: &Workspace,
    title: &str,
    repos: &[String],
    include_dependents: bool,
    branch: Option<String>,
) -> Result<TaskPlan> {
    if repos.is_empty() {
        return Err(PesError::msg("name the repos the task touches with --repos a,b (see `pes workspace status`)"));
    }
    for r in repos {
        if !ws.repos.iter().any(|x| &x.name == r) {
            return Err(PesError::msg(format!(
                "unknown repo '{r}' (known: {})",
                ws.repos.iter().map(|x| x.name.as_str()).collect::<Vec<_>>().join(", ")
            )));
        }
    }
    let wanted: BTreeSet<String> =
        if include_dependents { ws.affected(repos).into_iter().collect() } else { repos.iter().cloned().collect() };
    let ordered: Vec<String> = ws.order()?.into_iter().filter(|r| wanted.contains(&r.name)).map(|r| r.name.clone()).collect();
    let contracts = ws
        .repos
        .iter()
        .filter(|r| ordered.contains(&r.name))
        .flat_map(|r| r.contracts.iter().map(move |c| format!("{}/{}", r.path, c)))
        .collect();
    Ok(TaskPlan {
        number: next_task_number(&root.join("tasks")),
        slug: slugify(title),
        title: title.to_string(),
        repos: ordered,
        branch,
        contracts,
    })
}

/// Write `tasks/NNN-slug.md` describing the task across repos.
pub fn write_task(root: &Path, ws: &Workspace, plan: &TaskPlan, worktrees: &[Created]) -> Result<PathBuf> {
    let dir = root.join("tasks");
    std::fs::create_dir_all(&dir).map_err(|e| PesError::io(dir.display().to_string(), e))?;
    let file = dir.join(format!("{:03}-{}.md", plan.number, plan.slug));
    let mut s =
        format!("# Task: {}\n\nWorkspace: {} · Date: {}\n\n## Repositories (work in this order)\n", plan.title, ws.workspace.name, today());
    for (i, name) in plan.repos.iter().enumerate() {
        let repo = ws.repos.iter().find(|r| &r.name == name);
        let deps = repo.map(|r| r.depends_on.join(", ")).unwrap_or_default();
        let wt = worktrees.iter().find(|w| &w.repo == name);
        s.push_str(&format!(
            "{}. `{}`{}{}\n",
            i + 1,
            name,
            if deps.is_empty() { String::new() } else { format!(" (consumes: {deps})") },
            match (wt, &plan.branch) {
                (Some(w), _) => format!(" — worktree `{}` on branch `{}`", w.path.display(), w.branch),
                (None, Some(b)) => format!(" — branch `{b}`"),
                (None, None) => " — current branch".into(),
            }
        ));
    }
    if !plan.contracts.is_empty() {
        s.push_str("\n## Contracts that may need to change first\n");
        for c in &plan.contracts {
            s.push_str(&format!("- `{c}`\n"));
        }
    }
    s.push_str("\n## Per-repo workflow\nFor each repo in order: `pes context \"<task>\" --path <repo>`, implement, then `pes validate --path <repo>`; finish with `pes workspace validate`.\n");
    std::fs::write(&file, s).map_err(|e| PesError::io(file.display().to_string(), e))?;
    Ok(file)
}

#[derive(Debug, Clone)]
pub struct Created {
    pub repo: String,
    pub path: PathBuf,
    pub branch: String,
}

/// Create one git worktree per repo under `<root>/.worktrees/<slug>/<repo>` on `branch`
/// (created if missing).
pub fn create_worktrees(root: &Path, ws: &Workspace, plan: &TaskPlan, branch: &str) -> Result<Vec<Created>> {
    let mut out = Vec::new();
    for name in &plan.repos {
        let repo = ws.repos.iter().find(|r| &r.name == name).ok_or_else(|| PesError::msg(format!("unknown repo {name}")))?;
        let repo_dir = root.join(&repo.path);
        let wt = root.join(".worktrees").join(&plan.slug).join(name);
        if wt.exists() {
            return Err(PesError::msg(format!("{} already exists", wt.display())));
        }
        if let Some(p) = wt.parent() {
            std::fs::create_dir_all(p).map_err(|e| PesError::io(p.display().to_string(), e))?;
        }
        let exists = git(&repo_dir, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")]).is_some();
        let wt_str = wt.to_string_lossy().to_string();
        let args: Vec<&str> =
            if exists { vec!["worktree", "add", &wt_str, branch] } else { vec!["worktree", "add", "-b", branch, &wt_str] };
        let o =
            Command::new("git").args(&args).current_dir(&repo_dir).output().map_err(|e| PesError::msg(format!("cannot run git: {e}")))?;
        if !o.status.success() {
            return Err(PesError::msg(format!("git worktree add failed for {name}: {}", String::from_utf8_lossy(&o.stderr).trim())));
        }
        out.push(Created { repo: name.clone(), path: wt, branch: branch.to_string() });
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ws() -> Workspace {
        let r = |n: &str, d: &[&str]| Repo {
            name: n.into(),
            path: n.into(),
            role: String::new(),
            depends_on: d.iter().map(|s| s.to_string()).collect(),
            contracts: if n == "api" { vec!["openapi.json".into()] } else { vec![] },
        };
        Workspace {
            workspace: Meta { name: "shop".into() },
            repos: vec![r("web", &["api"]), r("api", &["contracts"]), r("contracts", &[]), r("docs", &[])],
        }
    }

    #[test]
    fn orders_dependencies_first_and_finds_dependents() {
        let w = ws();
        let order: Vec<&str> = w.order().unwrap().iter().map(|r| r.name.as_str()).collect();
        let pos = |n: &str| order.iter().position(|x| *x == n).unwrap();
        assert!(pos("contracts") < pos("api") && pos("api") < pos("web"));
        assert_eq!(w.affected(&["contracts".to_string()]), vec!["api", "contracts", "web"]);
        assert_eq!(w.affected(&["docs".to_string()]), vec!["docs"]);
    }

    #[test]
    fn rejects_cycles_and_unknown_dependencies() {
        let mut w = ws();
        w.repos[2].depends_on = vec!["web".into()];
        assert!(w.check().unwrap_err().to_string().contains("cycle"));
        let mut w2 = ws();
        w2.repos[0].depends_on = vec!["ghost".into()];
        assert!(w2.check().unwrap_err().to_string().contains("unknown repo"));
    }

    #[test]
    fn plan_includes_dependents_in_order_with_contracts() {
        let d = tempfile::tempdir().unwrap();
        let p = plan_task(d.path(), &ws(), "Add pagination", &["api".to_string()], true, None).unwrap();
        assert_eq!(p.repos, vec!["api", "web"]);
        assert_eq!(p.contracts, vec!["api/openapi.json"]);
        assert_eq!(p.slug, "add-pagination");
        assert!(plan_task(d.path(), &ws(), "x", &[], true, None).is_err());
    }

    fn run_git(dir: &Path, args: &[&str]) {
        let ok =
            Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).current_dir(dir).status().unwrap().success();
        assert!(ok, "git {args:?} failed");
    }

    #[test]
    fn creates_real_worktrees_on_a_new_branch() {
        let d = tempfile::tempdir().unwrap();
        let mut repos = Vec::new();
        for n in ["api", "web"] {
            let p = d.path().join(n);
            std::fs::create_dir_all(&p).unwrap();
            run_git(&p, &["init", "-q"]);
            std::fs::write(p.join("README.md"), n).unwrap();
            run_git(&p, &["add", "."]);
            run_git(&p, &["commit", "-q", "-m", "init"]);
            repos.push(Repo {
                name: n.into(),
                path: n.into(),
                role: String::new(),
                depends_on: if n == "web" { vec!["api".into()] } else { vec![] },
                contracts: vec![],
            });
        }
        let w = Workspace { workspace: Meta { name: "t".into() }, repos };
        assert_eq!(discover(d.path()).len(), 2);
        let plan = plan_task(d.path(), &w, "Add field", &["api".to_string()], true, Some("task/add-field".into())).unwrap();
        let created = create_worktrees(d.path(), &w, &plan, "task/add-field").unwrap();
        assert_eq!(created.len(), 2);
        assert!(created[0].path.join("README.md").exists());
        let st = status(d.path(), &w);
        assert!(st.iter().all(|s| s.exists && s.dirty == Some(0)));
        let file = write_task(d.path(), &w, &plan, &created).unwrap();
        let text = std::fs::read_to_string(file).unwrap();
        assert!(text.contains("worktree") && text.contains("task/add-field"), "{text}");
        assert!(create_worktrees(d.path(), &w, &plan, "task/add-field").is_err(), "existing worktree is refused");
    }
}
