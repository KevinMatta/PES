use crate::app::App;
use crate::cli::RatchetArgs;
use anyhow::Result;
use pes_core::{Exceptions, PES_DIR};
use pes_plugin::Phase;
use pes_runner::{load_project, run, RunOptions};

/// Lower every baseline ceiling to what the full run finds now, dropping entries that reach zero.
/// A ceiling never goes up: a run that finds more leaves the entry alone and `pes validate` fails.
pub fn run_ratchet(app: &App, a: RatchetArgs) -> Result<i32> {
    let project = load_project(&a.path, &app.bundle)?;
    let report = run(&app.env(), &project, &RunOptions { phase: Phase::Full, ..Default::default() })?;
    if report.tightenable.is_empty() {
        println!("Nothing to lower: every baseline entry still covers what it allows.");
        return Ok(0);
    }
    let mut items = project.exceptions.items.clone();
    for t in &report.tightenable {
        let check = t.check.as_deref().unwrap_or("*");
        let verdict = if t.to == 0 { "fixed, entry removed".to_string() } else { format!("{} -> {}", t.from, t.to) };
        println!("  {} [{check}]  {verdict}", t.standard);
        if t.to > 0 {
            items[t.index].max = Some(t.to);
        }
    }
    let gone: std::collections::BTreeSet<usize> = report.tightenable.iter().filter(|t| t.to == 0).map(|t| t.index).collect();
    let items: Vec<_> = items.into_iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, e)| e).collect();
    if a.dry_run {
        println!("\n(dry run: nothing written)");
        return Ok(0);
    }
    let text = toml::to_string(&Exceptions { items })?;
    std::fs::write(project.root.join(PES_DIR).join("exceptions.toml"), text)?;
    println!("\nBaseline lowered. Commit .pes/exceptions.toml.");
    Ok(0)
}
