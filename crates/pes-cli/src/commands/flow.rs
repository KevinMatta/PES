use crate::cli::{FlowAction, FlowArgs};
use anyhow::{anyhow, bail, Context, Result};
use pes_core::flow::{self, BASE_URL_FILE, FLOWS_DIR, MAP_FILE};
use std::path::Path;

pub fn run(args: FlowArgs) -> Result<i32> {
    match args.action {
        FlowAction::Run { filter, base, path } => run_flows(&path, filter.as_deref(), base),
        FlowAction::Map { check, path } => write_map(&path, check),
    }
}

fn load(path: &Path) -> Result<Vec<flow::Flow>> {
    let flows = flow::load(path).map_err(|e| anyhow!(e))?;
    if flows.is_empty() {
        bail!("no flows found: add one file per user journey under {FLOWS_DIR}/ (name.flow)");
    }
    Ok(flows)
}

fn run_flows(path: &Path, filter: Option<&str>, base: Option<String>) -> Result<i32> {
    let mut flows = load(path)?;
    flows.retain(|f| filter.is_none_or(|wanted| f.name.contains(wanted)));
    if flows.is_empty() {
        bail!("no flow name contains `{}`", filter.unwrap_or_default());
    }
    let base = match base {
        Some(base) => base,
        None => std::fs::read_to_string(path.join(FLOWS_DIR).join(BASE_URL_FILE))
            .with_context(|| format!("pass --base or write the app's URL in {FLOWS_DIR}/{BASE_URL_FILE}"))?
            .trim()
            .to_string(),
    };
    let browser_was_open = pes_ui::is_running()?;
    let mut failed = 0;
    for flow in &flows {
        match pes_ui::run_flow(flow, &base) {
            Ok(()) => println!("PASS {}", flow.name),
            Err(failure) => {
                failed += 1;
                println!("FAIL {} ({FLOWS_DIR}/{}.flow:{}) `{}`: {}", flow.name, flow.name, failure.line, failure.step, failure.reason);
            }
        }
    }
    if !browser_was_open {
        pes_ui::stop()?;
    }
    println!("{} passed, {failed} failed", flows.len() - failed);
    Ok(i32::from(failed > 0))
}

fn write_map(path: &Path, check: bool) -> Result<i32> {
    let wanted = flow::render_map(&load(path)?);
    let file = path.join(MAP_FILE);
    let current = std::fs::read_to_string(&file).unwrap_or_default().replace("\r\n", "\n");
    if current == wanted {
        println!("{MAP_FILE} is up to date");
        return Ok(0);
    }
    if check {
        println!("{MAP_FILE} is out of date: run `pes flow map`");
        return Ok(1);
    }
    std::fs::write(&file, wanted)?;
    println!("wrote {MAP_FILE}");
    Ok(0)
}
