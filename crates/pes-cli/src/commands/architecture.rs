use crate::app::App;
use crate::cli::{ArchAction, ArchArgs, Format, PromptArgs};
use anyhow::{bail, Result};
use pes_context::arch::{module_graph, overview_markdown, to_mermaid, Container};
use pes_context::prompt::{assemble, prefix_unchanged, record_prefix, Layer, LayerKind};
use pes_context::{build_map, render_map, task_context};
use pes_plugin::active_standards;
use pes_runner::load_project;
use std::path::Path;
use std::process::Command;

pub fn arch(app: &App, a: ArchArgs) -> Result<i32> {
    match a.action {
        ArchAction::Graph { path, scope, depth, format, fail_on_cycle } => {
            let g = module_graph(&build_map(&path, scope.as_deref()), depth);
            match format {
                Format::Json => println!("{}", serde_json::to_string_pretty(&g)?),
                Format::Text => {
                    println!("```mermaid\n{}```", to_mermaid(&g));
                    if g.cycles.is_empty() {
                        println!("\nNo dependency cycles between modules.");
                    } else {
                        println!("\nDependency cycles:");
                        for c in &g.cycles {
                            println!("  {}", c.join(" <-> "));
                        }
                    }
                }
            }
            Ok(if fail_on_cycle && !g.cycles.is_empty() { 1 } else { 0 })
        }
        ArchAction::C4 { path, write, depth } => {
            let project = load_project(&path, &app.bundle)?;
            let map = build_map(&path, None);
            let graph = module_graph(&map, depth);
            let mut containers = Vec::new();
            let mut techs = Vec::new();
            for part in &project.config.parts {
                let (tech, kind) = app
                    .plugins
                    .get(&part.plugin)
                    .map(|p| (p.manifest.name.clone(), p.manifest.kind.clone()))
                    .unwrap_or_else(|| (part.plugin.clone(), "backend".into()));
                techs.push((part.dir.clone(), tech, kind));
            }
            for (dir, tech, kind) in &techs {
                let name = if dir == "." { project.config.project.name.as_str() } else { dir.as_str() };
                containers.push(Container { name, technology: tech.as_str(), kind: kind.as_str() });
            }
            let text = overview_markdown(&project.config.project.name, &containers, &map, &graph);
            if write {
                let file = path.join("docs").join("architecture").join("overview.md");
                if let Some(p) = file.parent() {
                    std::fs::create_dir_all(p)?;
                }
                std::fs::write(&file, text)?;
                println!("wrote {}", file.display());
            } else {
                print!("{text}");
            }
            Ok(0)
        }
    }
}

fn git_lines(root: &Path, args: &[&str]) -> Vec<String> {
    Command::new("git")
        .args(args)
        .current_dir(root)
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).lines().map(str::to_string).collect())
        .unwrap_or_default()
}

pub fn prompt(app: &App, a: PromptArgs) -> Result<i32> {
    let project = load_project(&a.path, &app.bundle).ok();
    let agents = std::fs::read_to_string(a.path.join("AGENTS.md")).unwrap_or_default();
    if agents.is_empty() && project.is_none() {
        bail!("{} has no AGENTS.md and is not a PES project; nothing stable to assemble", a.path.display());
    }
    let map = build_map(&a.path, None);
    let mut layers = vec![
        Layer::new(LayerKind::Static, "instructions", agents),
        Layer::new(LayerKind::SemiStatic, "repository-map", render_map(&map, 80)),
    ];

    let mut dynamic = String::new();
    let branch = git_lines(&a.path, &["rev-parse", "--abbrev-ref", "HEAD"]);
    if let Some(b) = branch.first() {
        dynamic.push_str(&format!("branch: {b}\n"));
        let status = git_lines(&a.path, &["status", "--short"]);
        dynamic.push_str(&format!("working tree: {} changed path(s)\n", status.len()));
        for l in status.iter().take(30) {
            dynamic.push_str(&format!("  {l}\n"));
        }
        let log = git_lines(&a.path, &["log", "-5", "--oneline"]);
        if !log.is_empty() {
            dynamic.push_str("recent commits:\n");
            for l in log {
                dynamic.push_str(&format!("  {l}\n"));
            }
        }
    } else {
        dynamic.push_str("not a git repository\n");
    }
    layers.push(Layer::new(LayerKind::Dynamic, "git-state", dynamic));

    if let Some(task) = &a.task {
        let (standards, exceptions) = match &project {
            Some(p) => {
                let mut tags = Vec::new();
                for e in &p.config.project.ecosystems {
                    if let Some(pl) = app.plugins.get(e) {
                        tags.extend(pl.tags());
                    }
                }
                (active_standards(&app.registry, &p.profile, &tags), p.exceptions.clone())
            }
            None => (app.registry.all().collect(), Default::default()),
        };
        let ctx = task_context(&a.path, &map, task, 15, &standards, &exceptions);
        layers.push(Layer::new(LayerKind::Task, "task-context", ctx.render()));
    }

    let prompt = assemble(layers);
    if a.check_prefix {
        match prefix_unchanged(&a.path, &prompt.prefix_hash) {
            None => eprintln!("prefix: first run, recorded"),
            Some(true) => eprintln!("prefix: UNCHANGED since last run (cache-friendly)"),
            Some(false) => eprintln!("prefix: CHANGED since last run (a provider prefix cache would miss)"),
        }
        if project.is_some() {
            record_prefix(&a.path, &prompt.prefix_hash)?;
        }
    }
    if a.summary {
        print!("{}", prompt.summary());
        return Ok(0);
    }
    let wanted = match a.layer.as_str() {
        "all" => None,
        "static" => Some(LayerKind::Static),
        "semistatic" => Some(LayerKind::SemiStatic),
        "dynamic" => Some(LayerKind::Dynamic),
        "task" => Some(LayerKind::Task),
        other => bail!("unknown layer '{other}' (static, semistatic, dynamic, task, all)"),
    };
    match wanted {
        None => print!("{}", prompt.render()),
        Some(k) => {
            for l in prompt.layers.iter().filter(|l| l.kind == k) {
                print!("{}", l.content);
            }
        }
    }
    eprint!("{}", prompt.summary());
    Ok(0)
}
