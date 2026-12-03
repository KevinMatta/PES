use crate::app::App;
use crate::cli::{Format, UpdateArgs};
use anyhow::{bail, Result};
use pes_agents::{expected_files, AgentInput, AGENTS_VERSION};
use pes_core::PES_VERSION;
use pes_generate::TEMPLATES_VERSION;
use pes_migrate::{apply, plan, Change, Target};
use pes_plugin::active_standards;
use pes_runner::load_project;
use pes_standards::STANDARDS_VERSION;
use std::collections::BTreeMap;

fn show(title: &str, list: &[Change]) {
    if list.is_empty() {
        return;
    }
    println!("\n{title}");
    for c in list {
        let v = match (&c.from, &c.to) {
            (Some(f), Some(t)) => format!("{f} -> {t}"),
            (None, Some(t)) => format!("new ({t})"),
            (Some(f), None) => format!("was {f}"),
            (None, None) => String::new(),
        };
        println!("  {}{} {} {} [{:?}] {}", if c.breaking { "BREAKING " } else { "" }, c.id, c.name, v, c.level, c.note);
    }
}

pub fn run(app: &App, a: UpdateArgs) -> Result<i32> {
    let mut project = load_project(&a.path, &app.bundle)?;
    let mut tags = Vec::new();
    let mut plugin_versions = BTreeMap::new();
    for e in &project.config.project.ecosystems {
        if let Some(p) = app.plugins.get(e) {
            tags.extend(p.tags());
            plugin_versions.insert(e.clone(), p.manifest.version.clone());
        }
    }
    let active = active_standards(&app.registry, &project.profile, &tags);
    let target = Target {
        pes: PES_VERSION.into(),
        standards: STANDARDS_VERSION.into(),
        templates: TEMPLATES_VERSION.into(),
        agents: AGENTS_VERSION.into(),
        plugins: plugin_versions,
    };
    let p = plan(&project.root, &project.config, &active, &target, &app.bundle)?;

    if a.format == Format::Json {
        println!(
            "{}",
            serde_json::json!({
                "noop": p.is_noop(), "breaking": p.breaking(),
                "added": p.added.iter().map(|c| &c.id).collect::<Vec<_>>(),
                "removed": p.removed.iter().map(|c| &c.id).collect::<Vec<_>>(),
                "changed": p.changed.iter().map(|c| &c.id).collect::<Vec<_>>(),
                "version_moves": p.version_moves,
                "migrations": p.migrations.iter().map(|m| &m.description).collect::<Vec<_>>(),
            })
        );
    } else {
        println!("PES update impact for {}", project.config.project.name);
        if !p.has_lock {
            println!("note: no .pes/standards.lock.toml; every active standard is shown as new. Applying records the baseline.");
        }
        for (what, from, to) in &p.version_moves {
            println!("  {what}: {from} -> {to}");
        }
        show("Added", &p.added);
        show("Changed", &p.changed);
        show("Removed", &p.removed);
        if !p.migrations.is_empty() {
            println!("\nMigrations");
            for m in &p.migrations {
                println!("  [{}] {} ({} step(s) in {})", m.plugin, m.description, m.steps.len(), m.part_dir);
            }
        }
        if p.is_noop() {
            println!("Already up to date.");
        } else if p.breaking() {
            println!("\nThis update contains BREAKING changes: run `pes validate` after applying and fix or record exceptions.");
        }
        println!("\nExceptions in .pes/exceptions.toml and architectural decisions are never modified by update.");
    }

    if !a.apply {
        if !p.is_noop() {
            println!("\nNothing was changed. Re-run with --apply to apply.");
        }
        return Ok(0);
    }
    if p.is_noop() {
        return Ok(0);
    }
    let results = apply(&project.root, &mut project.config, &p, &target, &active)?;
    for r in &results {
        println!("  {} {}", if r.applied { "applied" } else { "skipped" }, r.note);
    }

    // Regenerate agent instructions from the (new) canonical sources.
    let input = AgentInput {
        bundle: &app.bundle,
        registry: &app.registry,
        plugins: &app.plugins,
        config: &project.config,
        profile: &project.profile,
        project_notes: project.notes.as_deref(),
    };
    for (rel, bytes) in expected_files(&input)? {
        let path = project.root.join(&rel);
        if std::fs::read(&path).map(|h| h == bytes).unwrap_or(false) {
            continue;
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        if let Err(e) = std::fs::write(&path, bytes) {
            bail!("cannot write {}: {e}", path.display());
        }
        println!("  synced {rel}");
    }
    println!("Update applied. Run `pes validate` to see the effect of new rules.");
    Ok(0)
}
