//! AI evaluation: reference tasks agents attempt in a prepared workspace, scored by
//! deterministic checks (standards, task assertions, regression tests, maintainability).

use crate::app::App;
use crate::cli::{EvalAction, EvalArgs};
use anyhow::{bail, Context, Result};
use pes_context::metrics;
use pes_core::{Status, PES_DIR};
use pes_generate::{plan, write, Request};
use pes_plugin::{CheckDef, Phase};
use pes_runner::{check_on_dir, load_project, run, RunOptions};
use serde::Deserialize;
use std::path::Path;

#[derive(Debug, Deserialize)]
struct Task {
    id: String,
    title: String,
    stack: String,
    #[serde(default)]
    profile: Option<String>,
    prompt: String,
    #[serde(default, rename = "assert")]
    asserts: Vec<CheckDef>,
}

fn load_task(app: &App, id: &str) -> Result<Task> {
    let path = format!("evals/{id}/task.toml");
    let text = app.bundle.text(&path).with_context(|| format!("unknown eval task '{id}' (see `pes eval list`)"))?;
    toml::from_str(text).with_context(|| format!("invalid {path}"))
}

pub fn run_eval(app: &App, a: EvalArgs) -> Result<i32> {
    match a.action {
        EvalAction::List => {
            let ids = app.bundle.child_dirs("evals");
            if ids.is_empty() {
                println!("no eval tasks installed");
            }
            for id in ids {
                let t = load_task(app, &id)?;
                println!("{:<26} {:<12} {}", t.id, t.stack, t.title);
            }
            Ok(0)
        }
        EvalAction::Prepare { id, dir } => prepare(app, &id, &dir),
        EvalAction::Score { id, dir } => score(app, &id, &dir),
    }
}

fn prepare(app: &App, id: &str, dir: &Path) -> Result<i32> {
    let task = load_task(app, id)?;
    let req = Request {
        bundle: &app.bundle,
        registry: &app.registry,
        plugins: &app.plugins,
        name: "EvalApp",
        stack: &task.stack,
        profile: task.profile.as_deref(),
        architecture: None,
        agents: vec!["generic".into()],
        ci: "github-actions".into(),
        quality: "standard".into(),
        security: "baseline".into(),
        observability: "development".into(),
        testing: None,
    };
    let p = plan(&req)?;
    write(&p, dir, false)?;

    // Overlay the task's starter files (partial or deliberately imperfect code) over the project.
    let prefix = format!("evals/{id}/starter/");
    let mut overlaid = 0;
    for (path, bytes) in app.bundle.files_under(&prefix) {
        let dest = dir.join(&path[prefix.len()..]);
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(dest, bytes)?;
        overlaid += 1;
    }
    super::create::run_stack_commands(app, &p.config, dir, super::create::Phase::Setup)?;

    let task_md = format!(
        "# Task: {}\n\n{}\n\nWork only inside this directory. Follow AGENTS.md. Finish with evidence: `pes validate` output and test results.\n",
        task.title, task.prompt
    );
    std::fs::write(dir.join("TASK.md"), &task_md)?;
    println!("prepared '{id}' in {} ({} starter file(s) overlaid)", dir.display(), overlaid);
    println!("\n--- prompt for the agent (also in TASK.md) ---\n{task_md}");
    println!("After the agent finishes: pes eval score {id} --dir {}", dir.display());
    println!("Optionally record resource use: pes metrics record --agent <name> --task eval:{id} --path {} ...", dir.display());
    Ok(0)
}

fn mark(ok: bool) -> &'static str {
    if ok {
        "PASS"
    } else {
        "FAIL"
    }
}

fn score(app: &App, id: &str, dir: &Path) -> Result<i32> {
    let task = load_task(app, id)?;
    if !dir.join(PES_DIR).join("pes.toml").exists() {
        bail!("{} is not a prepared eval workspace (run `pes eval prepare {id} --dir ...`)", dir.display());
    }
    let project = load_project(dir, &app.bundle)?;
    let env = app.env();

    // 1. Standards respected.
    let report = run(&env, &project, &RunOptions { phase: Phase::Full, ..Default::default() })?;
    let standards_ok = report.ok();

    // 2. Task correctness: the task's own assertions.
    let mut assertion_failures = Vec::new();
    for assertion in &task.asserts {
        let r = check_on_dir(&env, assertion, dir)?;
        if r.status != Status::Passed {
            assertion_failures.push(assertion.message.clone());
        }
    }
    let correct = assertion_failures.is_empty();

    // 3. No regressions: the stack's own build and test commands.
    let regress = super::create::run_stack_commands(app, &project.config, dir, super::create::Phase::Verify).is_ok();

    // 4. Maintainability: structural findings (complexity, clean code, SOLID, architecture).
    let maint_cats = ["complexity", "clean-code", "solid", "architecture"];
    let maint_fail: Vec<&str> = report
        .results
        .iter()
        .filter(|r| r.status == Status::Failed)
        .filter(|r| app.registry.get(&r.standard).is_some_and(|s| maint_cats.contains(&s.category.as_str())))
        .map(|r| r.standard.as_str())
        .collect();

    println!("Eval '{}' — {}", task.id, task.title);
    println!("  {}  respects PES standards (pes validate)", mark(standards_ok));
    println!("  {}  task assertions ({} defined)", mark(correct), task.asserts.len());
    for m in &assertion_failures {
        println!("        missing: {m}");
    }
    println!("  {}  no regressions (stack build + tests)", mark(regress));
    println!(
        "  {}  maintainable (no complexity/clean-code/SOLID/architecture failures){}",
        mark(maint_fail.is_empty()),
        if maint_fail.is_empty() { String::new() } else { format!(": {}", maint_fail.join(", ")) }
    );

    let recs: Vec<_> = metrics::load(dir)?.into_iter().filter(|r| r.task == format!("eval:{id}")).collect();
    match recs.last() {
        Some(r) => println!(
            "  info  resources: input {} output {} cost {} duration {}s (as recorded)",
            r.input_tokens.map(|n| n.to_string()).unwrap_or_else(|| "n/a".into()),
            r.output_tokens.map(|n| n.to_string()).unwrap_or_else(|| "n/a".into()),
            r.cost_usd.map(|c| format!("${c:.4}")).unwrap_or_else(|| "n/a".into()),
            r.duration_secs.map(|n| n.to_string()).unwrap_or_else(|| "n/a".into()),
        ),
        None => println!("  info  resources: none recorded"),
    }
    let passed = standards_ok && correct && regress && maint_fail.is_empty();
    println!("\nResult: {}", if passed { "PASS" } else { "FAIL" });
    Ok(if passed { 0 } else { 1 })
}
