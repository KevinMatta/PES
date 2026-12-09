use pes_core::{CheckResult, Report, Severity, Status};
use pes_standards::Registry;
use std::collections::BTreeMap;

fn sev(s: Severity) -> &'static str {
    match s {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "info",
    }
}

const FINDINGS_SHOWN: usize = 3;

/// Human-readable report. Failures are detailed; passes are summarised. Without `all`, each
/// check lists its first findings only, so a repository with old debt stays readable.
pub fn print_report(title: &str, report: &Report, registry: &Registry, all: bool) {
    println!("{title}");
    for r in report.results.iter().filter(|r| r.status == Status::Failed) {
        let name = registry.get(&r.standard).map(|s| s.name.as_str()).unwrap_or("");
        println!("\nFAIL {}  {}  [{}]", r.standard, name, r.check);
        let shown = if all { r.findings.len() } else { FINDINGS_SHOWN.min(r.findings.len()) };
        for f in &r.findings[..shown] {
            let loc = f.location.as_deref().unwrap_or("-");
            println!("  {} {}: {}", sev(f.severity), loc, f.message);
            if let Some(d) = &f.detail {
                for line in d.lines().take(25) {
                    println!("      | {line}");
                }
            }
        }
        if shown < r.findings.len() {
            println!("  ... {} more of the same (add --all to list them)", r.findings.len() - shown);
        }
        if let Some(fix) = r.findings.first().and_then(|f| f.fix.as_ref()) {
            println!("      fix: {fix}");
        }
    }
    let exempt: Vec<&CheckResult> = report.results.iter().filter(|r| r.status == Status::Exempt).collect();
    if all {
        for r in &exempt {
            println!("\nEXEMPT {}  [{}]  {}", r.standard, r.check, r.note.as_deref().unwrap_or(""));
        }
    } else if !exempt.is_empty() {
        println!("\nExempt: {} checks covered by .pes/exceptions.toml (add --all to list them)", exempt.len());
    }
    if !report.tightenable.is_empty() {
        println!("\nBaseline can shrink ({} entries): run `pes ratchet` to lock in what you fixed.", report.tightenable.len());
    }
    let skipped: Vec<&CheckResult> = report.results.iter().filter(|r| r.status == Status::Skipped).collect();
    if !skipped.is_empty() {
        println!("\nSkipped ({}):", skipped.len());
        for r in skipped {
            println!("  {}  [{}]  {}", r.standard, r.check, r.note.as_deref().unwrap_or(""));
        }
    }

    let (passed, failed) = standards_outcome(report);
    let listed = if all { format!(": {}", passed.join(", ")) } else { String::new() };
    println!("\nStandards passed ({}){listed}", passed.len());
    println!("Standards failed ({}): {}", failed.len(), failed.join(", "));
    println!(
        "Checks: {} passed, {} failed, {} exempt, {} skipped | errors: {}, warnings: {}",
        report.count(Status::Passed),
        report.count(Status::Failed),
        report.count(Status::Exempt),
        report.count(Status::Skipped),
        report.errors(),
        report.warnings()
    );
    println!("Result: {}", if report.ok() { "OK" } else { "FAILED" });
}

/// A standard passes when all its executed checks passed; fails if any failed.
pub fn standards_outcome(report: &Report) -> (Vec<String>, Vec<String>) {
    let mut by_std: BTreeMap<&str, (bool, bool)> = BTreeMap::new();
    for r in &report.results {
        let e = by_std.entry(r.standard.as_str()).or_insert((false, false));
        match r.status {
            Status::Passed => e.0 = true,
            Status::Failed => e.1 = true,
            _ => {}
        }
    }
    let passed = by_std.iter().filter(|(_, v)| v.0 && !v.1).map(|(k, _)| k.to_string()).collect();
    let failed = by_std.iter().filter(|(_, v)| v.1).map(|(k, _)| k.to_string()).collect();
    (passed, failed)
}

pub fn report_json(report: &Report) -> serde_json::Value {
    let (passed, failed) = standards_outcome(report);
    serde_json::json!({
        "ok": report.ok(),
        "errors": report.errors(),
        "warnings": report.warnings(),
        "standards_passed": passed,
        "standards_failed": failed,
        "results": report.results,
    })
}
