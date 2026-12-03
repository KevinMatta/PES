//! Context engineering commands: `context`, `map`, `metrics`.

use crate::app::App;
use crate::cli::{ContextArgs, Format, MapArgs, MetricsAction, MetricsArgs};
use anyhow::Result;
use pes_context::{build_map, metrics, render_map, task_context};
use pes_plugin::active_standards;
use pes_runner::load_project;

pub fn map(_app: &App, a: MapArgs) -> Result<i32> {
    let map = build_map(&a.path, a.scope.as_deref());
    match a.format {
        Format::Text => {
            if map.files.is_empty() {
                println!("no supported source files found (C#, TypeScript, Rust)");
            } else {
                print!("{}", render_map(&map, a.max_lines));
            }
        }
        Format::Json => println!("{}", serde_json::to_string_pretty(&map)?),
    }
    Ok(0)
}

pub fn context(app: &App, a: ContextArgs) -> Result<i32> {
    let map = build_map(&a.path, None);
    // Standards and exceptions are used when the directory is a PES project; plain repos still work.
    let (standards, exceptions) = match load_project(&a.path, &app.bundle) {
        Ok(p) => {
            let mut tags = Vec::new();
            for e in &p.config.project.ecosystems {
                if let Some(pl) = app.plugins.get(e) {
                    tags.extend(pl.tags());
                }
            }
            let ids: Vec<String> = active_standards(&app.registry, &p.profile, &tags).iter().map(|s| s.id.clone()).collect();
            (ids, p.exceptions)
        }
        Err(_) => (app.registry.all().map(|s| s.id.clone()).collect(), Default::default()),
    };
    let refs: Vec<&pes_core::Standard> = standards.iter().filter_map(|id| app.registry.get(id)).collect();
    let ctx = task_context(&a.path, &map, &a.task, a.limit, &refs, &exceptions);
    match a.format {
        Format::Text => print!("{}", ctx.render()),
        Format::Json => println!("{}", serde_json::to_string_pretty(&ctx)?),
    }
    Ok(0)
}

fn fmt_opt(v: Option<u64>) -> String {
    v.map(|n| n.to_string()).unwrap_or_else(|| "n/a".into())
}

pub fn metrics(_app: &App, a: MetricsArgs) -> Result<i32> {
    match a.action {
        MetricsAction::Record {
            agent,
            task,
            input_tokens,
            output_tokens,
            cached_tokens,
            cost_usd,
            tool_calls,
            retries,
            duration_secs,
            human_interventions,
            accepted,
            rework,
            path,
        } => {
            metrics::append(
                &path,
                metrics::Record {
                    agent,
                    task,
                    input_tokens,
                    output_tokens,
                    cached_tokens,
                    cost_usd,
                    tool_calls,
                    retries,
                    duration_secs,
                    human_interventions,
                    accepted,
                    rework,
                    ..Default::default()
                },
            )?;
            println!("recorded in {}", metrics::store_path(&path).display());
        }
        MetricsAction::Report { path } => {
            let records = metrics::load(&path)?;
            if records.is_empty() {
                println!("no metrics recorded yet (`pes metrics record --agent <name> --task <id> ...`)");
                return Ok(0);
            }
            println!("Only values you recorded are shown; n/a means not provided. PES never estimates tokens or cost.\n");
            for (agent, s) in metrics::summarize(&records) {
                println!("{agent}: {} task(s)", s.tasks);
                println!("  input {}  output {}  cached {}", fmt_opt(s.input_tokens), fmt_opt(s.output_tokens), fmt_opt(s.cached_tokens));
                println!("  cost USD {}", s.cost_usd.map(|c| format!("{c:.4}")).unwrap_or_else(|| "n/a".into()));
                println!(
                    "  tool calls {}  retries {}  duration {}s  human interventions {}",
                    fmt_opt(s.tool_calls),
                    fmt_opt(s.retries),
                    fmt_opt(s.duration_secs),
                    fmt_opt(s.human_interventions)
                );
                if s.with_acceptance_info > 0 {
                    println!("  accepted {}/{}  rework {}", s.accepted, s.with_acceptance_info, s.rework);
                }
                if let Some(r) = s.cache_ratio {
                    println!("  cache ratio {:.0}% of input tokens", r * 100.0);
                }
            }
        }
    }
    Ok(0)
}
