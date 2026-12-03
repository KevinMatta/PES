use crate::app::App;
use crate::cli::{StandardsAction, StandardsArgs};
use anyhow::{bail, Result};
use pes_core::Level;
use pes_plugin::active_standards;
use pes_runner::load_project;

fn level_name(l: Level) -> &'static str {
    match l {
        Level::Mandatory => "MANDATORY",
        Level::Recommended => "RECOMMENDED",
        Level::Contextual => "CONTEXTUAL",
    }
}

pub fn run(app: &App, a: StandardsArgs) -> Result<i32> {
    match a.action {
        StandardsAction::List { category, level, project } => {
            let mut list: Vec<&pes_core::Standard> = match &project {
                Some(p) => {
                    let proj = load_project(p, &app.bundle)?;
                    let mut tags = Vec::new();
                    for e in &proj.config.project.ecosystems {
                        if let Some(pl) = app.plugins.get(e) {
                            tags.extend(pl.tags());
                        }
                    }
                    active_standards(&app.registry, &proj.profile, &tags)
                }
                None => app.registry.all().collect(),
            };
            if let Some(c) = &category {
                list.retain(|s| &s.category == c);
            }
            if let Some(l) = &level {
                list.retain(|s| level_name(s.level).eq_ignore_ascii_case(l));
            }
            for s in &list {
                println!("{:<14} {:<11} {:<14} {}", s.id, level_name(s.level), s.category, s.name);
            }
            println!("\n{} standards", list.len());
            Ok(0)
        }
        StandardsAction::Show { id } => {
            let Some(s) = app.registry.get(&id) else {
                bail!("unknown standard '{id}'");
            };
            println!("{} {}  (v{})", s.id, s.name, s.version);
            println!("category: {}  level: {}  layer: {:?}", s.category, level_name(s.level), s.layer);
            println!("applies to: {}", s.applies_to.join(", "));
            if !s.tools.is_empty() {
                println!("tools: {}", s.tools.join(", "));
            }
            println!("\n{}\n", s.summary);
            println!("{}", s.body);
            if let Some(e) = &s.exceptions {
                println!("\nExceptions: {e}");
            }
            if let Some(r) = &s.manual_review_reason {
                println!("Manual review because: {r}");
            }
            for r in &s.references {
                println!("ref: {r}");
            }
            let checks: Vec<String> = app
                .plugins
                .all()
                .flat_map(|p| p.checks.iter().filter(|c| c.standard == id).map(move |c| format!("{}/{}", p.manifest.id, c.id)))
                .collect();
            println!("enforced by: {}", if checks.is_empty() { "(review only)".into() } else { checks.join(", ") });
            Ok(0)
        }
        StandardsAction::Verify => verify(app),
    }
}

/// Catalogue integrity: schema, plugin cross-references, and rule fixtures.
fn verify(app: &App) -> Result<i32> {
    let mut problems = app.registry.validate();
    problems.extend(app.plugins.validate_against(&app.registry));
    problems.extend(pes_plugin::profiles::validate_content(&app.bundle, &app.registry, &app.plugins));
    problems.extend(crate::commands::fixtures::run_fixtures(app)?);
    if problems.is_empty() {
        println!("catalogue OK: {} standards, {} plugins", app.registry.len(), app.plugins.all().count());
        Ok(0)
    } else {
        for p in &problems {
            println!("problem: {p}");
        }
        println!("\n{} problem(s)", problems.len());
        Ok(1)
    }
}
