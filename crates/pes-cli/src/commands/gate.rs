use crate::app::App;
use crate::cli::GateArgs;
use anyhow::Result;
use pes_core::Status;
use pes_plugin::Phase;
use pes_runner::diff::{git_changes, review};
use pes_runner::{load_project, run, RunOptions};

/// Gate stages and the standard categories that belong to each.
const STAGES: [(&str, &[&str]); 6] = [
    (
        "Build and static analysis",
        &["quality", "clean-code", "solid", "simplicity", "complexity", "patterns", "performance", "observability", "frontend"],
    ),
    ("Architecture tests", &["architecture"]),
    ("Security checks", &["security", "dependencies"]),
    ("Relevant tests", &["testing"]),
    ("Contract validation", &["api", "database"]),
    ("Governance and documentation", &["governance", "documentation", "ai-agents"]),
];

pub fn run_gate(app: &App, a: GateArgs) -> Result<i32> {
    let project = load_project(&a.path, &app.bundle)?;
    let opts = RunOptions { phase: Phase::Full, strict_tools: a.strict_tools, ..Default::default() };
    let report = run(&app.env(), &project, &opts)?;
    println!("PES gate: {} (profile {})\n", project.config.project.name, project.config.project.profile);

    let mut ok = report.ok();
    for (label, cats) in STAGES {
        let in_stage: Vec<_> =
            report.results.iter().filter(|r| app.registry.get(&r.standard).is_some_and(|s| cats.contains(&s.category.as_str()))).collect();
        let ran = in_stage.iter().filter(|r| r.status != Status::Skipped).count();
        let failed: Vec<&str> = in_stage.iter().filter(|r| r.status == Status::Failed).map(|r| r.standard.as_str()).collect();
        let verdict = if in_stage.is_empty() {
            "n/a (no checks for this project)".to_string()
        } else if failed.is_empty() {
            format!("PASS ({ran} checks run, {} skipped)", in_stage.len() - ran)
        } else {
            format!("FAIL: {}", failed.join(", "))
        };
        println!("  {label:<30} {verdict}");
    }

    if !project.exceptions.items.iter().any(|e| e.max.is_some()) {
        println!("  {:<30} n/a (no baseline)", "Baseline ratchet");
    } else if report.tightenable.is_empty() {
        println!("  {:<30} PASS", "Baseline ratchet");
    } else {
        println!("  {:<30} FAIL: {} entries can shrink, run `pes ratchet`", "Baseline ratchet", report.tightenable.len());
        ok = false;
    }

    if a.skip_diff {
        println!("  {:<30} skipped (--skip-diff)", "Diff review");
    } else {
        match git_changes(&a.path, &a.base) {
            Err(e) => println!("  {:<30} skipped: {e}", "Diff review"),
            Ok(changes) => {
                let notes = review(&changes, a.max_diff_lines);
                let lines: usize = changes.iter().map(|c| c.added + c.deleted).sum();
                if notes.is_empty() {
                    println!("  {:<30} PASS ({} file(s), {lines} line(s) vs {})", "Diff review", changes.len(), a.base);
                } else {
                    println!("  {:<30} REVIEW ({} file(s), {lines} line(s) vs {})", "Diff review", changes.len(), a.base);
                    for n in &notes {
                        println!("      {} {}", n.standard, n.message);
                    }
                    if a.strict_review || notes.iter().any(|n| n.blocking) {
                        ok = false;
                    }
                }
            }
        }
    }

    if !report.ok() {
        println!("\nRun `pes validate` for findings and fixes.");
    }
    println!("\nGate: {}", if ok { "PASS" } else { "FAIL" });
    Ok(if ok { 0 } else { 1 })
}
