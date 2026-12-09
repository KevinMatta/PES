use crate::app::App;
use crate::cli::{Format, PhaseArg, ValidateArgs};
use crate::render;
use anyhow::Result;
use pes_plugin::Phase;
use pes_runner::{load_project, RunOptions};

pub fn run_validation(app: &App, a: &ValidateArgs) -> Result<(pes_core::Report, String)> {
    let project = load_project(&a.path, &app.bundle)?;
    let opts = RunOptions {
        phase: match a.phase {
            PhaseArg::Fast => Phase::Fast,
            PhaseArg::Full => Phase::Full,
        },
        scope: a.scope.clone(),
        category: a.category.clone(),
        standard: a.standard.clone(),
        strict_tools: a.strict_tools,
    };
    let title = format!(
        "PES validate: {} (profile {}, phase {})",
        project.config.project.name,
        project.config.project.profile,
        if a.phase == PhaseArg::Fast { "fast" } else { "full" }
    );
    let report = pes_runner::run(&app.env(), &project, &opts)?;
    Ok((report, title))
}

pub fn run(app: &App, a: ValidateArgs) -> Result<i32> {
    let (report, title) = run_validation(app, &a)?;
    match a.format {
        Format::Text => render::print_report(&title, &report, &app.registry, a.all),
        Format::Json => println!("{}", serde_json::to_string_pretty(&render::report_json(&report))?),
    }
    Ok(if report.ok() { 0 } else { 1 })
}
