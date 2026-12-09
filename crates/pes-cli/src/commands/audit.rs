use crate::app::App;
use crate::cli::{AuditArgs, Format};
use crate::render;
use anyhow::Result;
use pes_core::Level;
use pes_plugin::{active_standards, Phase};
use pes_runner::{load_project, run, RunOptions};

/// Scoped audit: mechanical findings for the scope, the standards that need judgment,
/// and size hotspots, all without scanning more than the scope.
pub fn run_audit(app: &App, a: AuditArgs) -> Result<i32> {
    let project = load_project(&a.path, &app.bundle)?;
    let opts = RunOptions { phase: Phase::Full, scope: a.scope.clone(), category: a.category.clone(), standard: None, strict_tools: false };
    let report = run(&app.env(), &project, &opts)?;

    if a.format == Format::Json {
        println!("{}", serde_json::to_string_pretty(&render::report_json(&report))?);
        return Ok(if report.ok() { 0 } else { 1 });
    }

    let scope_label = a.scope.clone().unwrap_or_else(|| "whole project".into());
    render::print_report(
        &format!(
            "PES audit: {} [{}]{}",
            project.config.project.name,
            scope_label,
            a.category.as_ref().map(|c| format!(" category {c}")).unwrap_or_default()
        ),
        &report,
        &app.registry,
        true,
    );

    // Standards in scope that no executable check covers: these need a reviewer's judgment.
    let mut tags = Vec::new();
    for e in &project.config.project.ecosystems {
        if let Some(p) = app.plugins.get(e) {
            tags.extend(p.tags());
        }
    }
    let covered: std::collections::BTreeSet<&str> = app.plugins.all().flat_map(|p| p.checks.iter().map(|c| c.standard.as_str())).collect();
    let review: Vec<_> = active_standards(&app.registry, &project.profile, &tags)
        .into_iter()
        .filter(|s| !covered.contains(s.id.as_str()))
        .filter(|s| a.category.as_ref().is_none_or(|c| &s.category == c))
        .collect();
    if !review.is_empty() {
        println!("\nNeeds judgment (no executable check; review the scope against these):");
        for s in review.iter().filter(|s| s.level != Level::Contextual) {
            println!("  {} {}", s.id, s.name);
        }
    }

    let map = pes_context::build_map(&a.path, a.scope.as_deref());
    let mut big: Vec<&pes_context::FileEntry> = map.files.iter().collect();
    big.sort_by_key(|f| std::cmp::Reverse(f.lines));
    if !big.is_empty() {
        println!("\nHotspots (largest files in scope):");
        for f in big.iter().take(5) {
            println!("  {} ({} lines, {} symbols, used by {})", f.path, f.lines, f.symbols.len(), f.inbound);
        }
    }
    Ok(if report.ok() { 0 } else { 1 })
}
