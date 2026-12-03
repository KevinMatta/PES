use crate::app::App;
use crate::cli::AdoptArgs;
use anyhow::{bail, Result};
use pes_agents::KNOWN_AGENTS;
use pes_core::fs::{list_files, today};
use pes_core::{Status, PES_DIR};
use pes_generate::{adopt_plan, write_missing, AdoptRequest};
use pes_plugin::Phase;
use pes_runner::{load_project, run, RunOptions};

pub fn run_adopt(app: &App, a: AdoptArgs) -> Result<i32> {
    if a.path.join(PES_DIR).join("pes.toml").exists() {
        bail!("{} is already a PES project (use `pes update` / `pes sync`)", a.path.display());
    }
    for ag in &a.agents {
        if !KNOWN_AGENTS.contains(&ag.as_str()) {
            bail!("unknown agent '{ag}' (known: {})", KNOWN_AGENTS.join(", "));
        }
    }
    let root = a.path.canonicalize()?;
    let name =
        a.name.clone().unwrap_or_else(|| root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "project".into()));
    let mut detected = app.plugins.detect(&list_files(&root));
    for spec in &a.ecosystems {
        let (plugin, dir) = spec.split_once(':').unwrap_or((spec.as_str(), "."));
        if app.plugins.get(plugin).is_none() {
            bail!("unknown ecosystem '{plugin}' (see `pes info plugins`)");
        }
        detected.retain(|d| d.plugin != plugin);
        detected.push(pes_plugin::Detected { plugin: plugin.to_string(), dir: dir.to_string(), marker: "(--ecosystem)".into() });
    }
    println!("Detected:");
    for d in &detected {
        println!("  {:<10} in {} (marker {})", d.plugin, d.dir, d.marker);
    }
    let req = AdoptRequest {
        bundle: &app.bundle,
        registry: &app.registry,
        plugins: &app.plugins,
        name: &name,
        profile: a.profile.as_deref(),
        detected: detected.iter().map(|d| (d.plugin.clone(), d.dir.clone())).collect(),
        agents: a.agents.clone(),
        ci: a.ci.clone(),
        quality: "standard".into(),
        security: "baseline".into(),
        observability: a.observability.clone(),
        testing: None,
    };
    let plan = adopt_plan(&req)?;
    println!("Profile: {}", plan.profile.id);
    if a.dry_run {
        for f in plan.files.keys() {
            println!("  would write {f}");
        }
        return Ok(0);
    }
    let (written, skipped) = write_missing(&plan, &root)?;
    for f in &written {
        println!("  wrote   {f}");
    }
    for f in &skipped {
        println!("  exists  {f} (left untouched)");
    }
    if skipped.iter().any(|f| f == "AGENTS.md" || f == "CLAUDE.md") {
        println!("\nYour existing AGENTS.md/CLAUDE.md were kept. Move project-specific guidance into .pes/instructions/project.md,");
        println!("then run `pes sync --force` to replace them with the generated files.");
    }

    if a.baseline {
        let project = load_project(&root, &app.bundle)?;
        let report = run(&app.env(), &project, &RunOptions { phase: Phase::Fast, ..Default::default() })?;
        let mut failing: Vec<String> = report.results.iter().filter(|r| r.status == Status::Failed).map(|r| r.standard.clone()).collect();
        failing.sort();
        failing.dedup();
        if !failing.is_empty() {
            let mut text = std::fs::read_to_string(root.join(PES_DIR).join("exceptions.toml")).unwrap_or_default();
            for id in &failing {
                text.push_str(&format!(
                    "\n[[exception]]\nstandard = \"{id}\"\nreason = \"baseline: pre-existing at adoption; fix or replace with a scoped exception\"\ndate = \"{}\"\n",
                    today()
                ));
            }
            std::fs::write(root.join(PES_DIR).join("exceptions.toml"), text)?;
            println!("\nBaseline recorded for {} failing standard(s): {}", failing.len(), failing.join(", "));
            println!("They show as EXEMPT; remove each entry as you fix it. New violations of other standards still fail.");
        } else {
            println!("\nNo failing standards at adoption: no baseline needed.");
        }
    }
    println!(
        "\nNext: pes validate{}",
        if a.baseline { "" } else { "   (add --baseline on adopt to track existing failures as exceptions)" }
    );
    Ok(0)
}
