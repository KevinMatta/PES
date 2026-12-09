use crate::app::App;
use crate::cli::CreateArgs;
use anyhow::{bail, Result};
use pes_agents::KNOWN_AGENTS;
use pes_generate::{plan, write, Request};
use pes_plugin::profiles::composites;
use std::io::{BufRead, IsTerminal, Write};
use std::path::PathBuf;

fn prompt(label: &str, default: Option<&str>) -> Result<String> {
    let mut out = std::io::stdout();
    match default {
        Some(d) => write!(out, "{label} [{d}]: ")?,
        None => write!(out, "{label}: ")?,
    }
    out.flush()?;
    let mut line = String::new();
    std::io::stdin().lock().read_line(&mut line)?;
    let t = line.trim();
    Ok(if t.is_empty() { default.unwrap_or("").to_string() } else { t.to_string() })
}

fn all_stacks(app: &App) -> Result<Vec<(String, String)>> {
    let mut v: Vec<(String, String)> =
        app.plugins.all().flat_map(|p| p.manifest.stacks.iter().map(|s| (s.id.clone(), s.description.clone()))).collect();
    v.extend(composites(&app.bundle)?.into_iter().map(|c| (c.id, c.description)));
    Ok(v)
}

pub fn run(app: &App, a: CreateArgs) -> Result<i32> {
    let interactive = !a.yes && std::io::stdin().is_terminal();
    let stacks = all_stacks(app)?;

    let stack = match a.stack.clone() {
        Some(s) => s,
        None if interactive => {
            println!("Available stacks:");
            for (id, d) in &stacks {
                println!("  {id:<16} {d}");
            }
            prompt("Stack", stacks.first().map(|s| s.0.as_str()))?
        }
        None => bail!("--stack is required (available: {})", stacks.iter().map(|s| s.0.as_str()).collect::<Vec<_>>().join(", ")),
    };
    let name = match a.name.clone() {
        Some(n) => n,
        None if interactive => prompt("Project name", None)?,
        None => bail!("--name is required"),
    };
    for ag in &a.agents {
        if !KNOWN_AGENTS.contains(&ag.as_str()) {
            bail!("unknown agent '{ag}' (known: {})", KNOWN_AGENTS.join(", "));
        }
    }

    let req = Request {
        bundle: &app.bundle,
        registry: &app.registry,
        plugins: &app.plugins,
        name: &name,
        stack: &stack,
        profile: a.profile.as_deref(),
        architecture: a.architecture.as_deref(),
        agents: a.agents.clone(),
        ci: a.ci.clone(),
        quality: a.quality.clone(),
        security: a.security.clone(),
        observability: a.observability.clone(),
        testing: a.testing.clone(),
    };
    let plan = plan(&req)?;
    let target: PathBuf = a.dir.clone().unwrap_or_else(|| PathBuf::from(&name));

    if a.dry_run {
        for f in plan.files.keys() {
            println!("{f}");
        }
        println!("\n{} files would be written to {}", plan.files.len(), target.display());
        return Ok(0);
    }

    let written = write(&plan, &target, a.force)?;
    println!("Created {} ({} files) in {}", name, written.len(), target.display());
    println!("Profile: {} · Ecosystems: {}", plan.profile.id, plan.config.project.ecosystems.join(", "));
    let external = pes_agents::external::load(&app.bundle)?;
    if !pes_agents::external::applicable(&external, &plan.config.project.ecosystems).is_empty() {
        println!("Recommended third-party skills available: `pes skills list`, then `pes skills install` (pinned, needs git and network).");
    }

    if !a.no_setup {
        run_stack_commands(app, &plan.config, &target, Phase::Setup)?;
    }

    if !a.verify {
        println!("\nNext: cd {} && pes validate --phase fast", target.display());
        return Ok(0);
    }

    // Prove the generated project works: build/test commands per part, then PES validation.
    run_stack_commands(app, &plan.config, &target, Phase::Verify)?;
    let va = crate::cli::ValidateArgs {
        all: false,
        path: target.clone(),
        phase: crate::cli::PhaseArg::Full,
        scope: None,
        category: None,
        standard: None,
        strict_tools: false,
        format: crate::cli::Format::Text,
    };
    super::validate::run(app, va)
}

/// Which stack commands to run after generation.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// Dependency install / lockfile creation. A missing tool is skipped with a notice.
    Setup,
    /// Build and tests. A missing tool or a failing command is an error.
    Verify,
}

/// Run each part's `setup` or `verify` commands inside its directory.
pub fn run_stack_commands(app: &App, config: &pes_core::ProjectConfig, target: &std::path::Path, phase: Phase) -> Result<()> {
    for part in &config.parts {
        let Some((_, stack_def)) = app.plugins.find_stack(&part.stack) else { continue };
        let dir = target.join(&part.dir);
        let (label, commands) = match phase {
            Phase::Setup => ("setup", &stack_def.setup),
            Phase::Verify => ("verify", &stack_def.verify),
        };
        for cmd in commands {
            let Some((tool, args)) = cmd.split_first() else { continue };
            println!("{label} [{}]: {}", part.dir, cmd.join(" "));
            match pes_runner::run_tool(tool, args, &dir, 1800) {
                Ok(r) if r.success => {}
                Ok(r) => {
                    println!("{}", r.tail);
                    bail!("{label} command failed: `{}` in {}", cmd.join(" "), dir.display());
                }
                Err(e) if phase == Phase::Setup => println!("  skipped: {e}"),
                Err(e) => return Err(e.into()),
            }
        }
    }
    Ok(())
}
