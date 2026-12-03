use crate::app::App;
use crate::cli::{PhaseArg, WorkspaceAction, WorkspaceArgs};
use anyhow::{bail, Result};
use pes_plugin::Phase;
use pes_runner::{load_project, run, RunOptions};
use pes_workspace::{create_worktrees, discover, plan_task, status, write_task, Meta, Workspace, FILE};

pub fn run_workspace(app: &App, a: WorkspaceArgs) -> Result<i32> {
    match a.action {
        WorkspaceAction::Init { path, name } => {
            if path.join(FILE).exists() {
                bail!("{} already exists", path.join(FILE).display());
            }
            let repos = discover(&path);
            if repos.is_empty() {
                bail!("no repositories (a directory with .git or .pes/pes.toml) found one level below {}", path.display());
            }
            let name = name.unwrap_or_else(|| {
                path.canonicalize()
                    .ok()
                    .and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
                    .unwrap_or_else(|| "workspace".into())
            });
            let ws = Workspace { workspace: Meta { name }, repos };
            ws.save(&path)?;
            println!(
                "wrote {} with {} repo(s): {}",
                path.join(FILE).display(),
                ws.repos.len(),
                ws.repos.iter().map(|r| r.name.as_str()).collect::<Vec<_>>().join(", ")
            );
            println!("Edit it to declare `depends_on` and `contracts` so tasks can find affected repositories.");
            Ok(0)
        }
        WorkspaceAction::Status { path } => {
            let ws = Workspace::load(&path)?;
            println!("workspace {}", ws.workspace.name);
            for s in status(&path, &ws) {
                if !s.exists {
                    println!("  {:<16} MISSING", s.name);
                    continue;
                }
                println!(
                    "  {:<16} branch {:<20} {} changed path(s)  {}",
                    s.name,
                    s.branch.unwrap_or_else(|| "(not a git repo)".into()),
                    s.dirty.map(|d| d.to_string()).unwrap_or_else(|| "?".into()),
                    if s.pes_project { "PES project" } else { "not adopted (pes adopt)" }
                );
            }
            Ok(0)
        }
        WorkspaceAction::Affected { repos, path } => {
            let ws = Workspace::load(&path)?;
            let affected = ws.affected(&repos);
            let ordered: Vec<&str> = ws.order()?.into_iter().map(|r| r.name.as_str()).filter(|n| affected.iter().any(|a| a == n)).collect();
            println!("{}", ordered.join(" -> "));
            Ok(0)
        }
        WorkspaceAction::Task { title, repos, no_dependents, branch, worktrees, path } => {
            let ws = Workspace::load(&path)?;
            if worktrees && branch.is_none() {
                bail!("--worktrees needs --branch <name>");
            }
            let plan = plan_task(&path, &ws, &title, &repos, !no_dependents, branch.clone())?;
            let created = match (&branch, worktrees) {
                (Some(b), true) => create_worktrees(&path, &ws, &plan, b)?,
                _ => Vec::new(),
            };
            let file = write_task(&path, &ws, &plan, &created)?;
            println!("task file: {}", file.display());
            println!("repos in order: {}", plan.repos.join(" -> "));
            for c in &created {
                println!("worktree {} on {} -> {}", c.repo, c.branch, c.path.display());
            }
            Ok(0)
        }
        WorkspaceAction::Validate { path, phase } => {
            let ws = Workspace::load(&path)?;
            let mut failed = 0;
            for repo in ws.order()? {
                let dir = path.join(&repo.path);
                if !dir.join(".pes").join("pes.toml").exists() {
                    println!("{:<16} skipped (not a PES project)", repo.name);
                    continue;
                }
                let project = load_project(&dir, &app.bundle)?;
                let opts = RunOptions { phase: if phase == PhaseArg::Fast { Phase::Fast } else { Phase::Full }, ..Default::default() };
                let report = run(&app.env(), &project, &opts)?;
                println!(
                    "{:<16} {} ({} error(s), {} warning(s))",
                    repo.name,
                    if report.ok() { "OK" } else { "FAILED" },
                    report.errors(),
                    report.warnings()
                );
                if !report.ok() {
                    failed += 1;
                }
            }
            Ok(if failed > 0 { 1 } else { 0 })
        }
    }
}
