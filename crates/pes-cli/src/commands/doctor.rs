use crate::app::App;
use crate::cli::DoctorArgs;
use anyhow::Result;
use pes_agents::{expected_files, AgentInput};
use pes_core::PES_DIR;
use pes_runner::{check_tool, load_project};

struct Tally {
    problems: usize,
}

impl Tally {
    fn ok(&self, what: &str) {
        println!("  ok       {what}");
    }
    fn warn(&mut self, what: &str) {
        self.problems += 1;
        println!("  PROBLEM  {what}");
    }
}

pub fn run(app: &App, a: DoctorArgs) -> Result<i32> {
    let mut t = Tally { problems: 0 };
    let project = if a.path.join(PES_DIR).join("pes.toml").exists() { Some(load_project(&a.path, &app.bundle)?) } else { None };

    println!("Tools");
    let ecosystems: Vec<String> = match &project {
        Some(p) => p.config.project.ecosystems.clone(),
        None => app.plugins.all().map(|p| p.manifest.id.clone()).collect(),
    };
    for eco in &ecosystems {
        let Some(plugin) = app.plugins.get(eco) else {
            t.warn(&format!("ecosystem '{eco}' has no installed plugin"));
            continue;
        };
        for req in &plugin.manifest.tools {
            let st = check_tool(req);
            if st.ok {
                t.ok(&format!("{} [{}] {}", st.name, eco, st.message))
            } else {
                t.warn(&format!("{} [{}] {}", st.name, eco, st.message))
            }
        }
    }

    println!("\nPES content");
    // Deep catalogue integrity (schema, check coverage, fixtures) is `pes standards verify`; doctor only
    // reports schema errors that would make the content unusable for this project.
    let schema_problems = app.registry.validate();
    if schema_problems.is_empty() {
        t.ok(&format!("catalogue loaded ({} standards, {} plugins)", app.registry.len(), app.plugins.all().count()));
    } else {
        for p in schema_problems.iter().take(5) {
            t.warn(p);
        }
    }

    match project {
        None => println!("\nNo PES project at {} (tool and catalogue checks only).", a.path.display()),
        Some(p) => {
            println!("\nProject {}", p.config.project.name);
            t.ok(&format!("config {PES_DIR}/pes.toml (PES {}, standards {})", p.config.pes.version, p.config.pes.standards_version));

            let input = AgentInput {
                bundle: &app.bundle,
                registry: &app.registry,
                plugins: &app.plugins,
                config: &p.config,
                profile: &p.profile,
                project_notes: p.notes.as_deref(),
            };
            let expected = expected_files(&input)?;
            let stale: Vec<&String> = expected
                .iter()
                .filter(|(rel, want)| std::fs::read(p.root.join(rel)).map(|h| h != **want).unwrap_or(true))
                .map(|(rel, _)| rel)
                .collect();
            if stale.is_empty() {
                t.ok(&format!("agent integration in sync ({} files for {})", expected.len(), p.config.project.agents.join(", ")));
            } else {
                t.warn(&format!(
                    "agent files out of date: {} (run `pes sync`)",
                    stale.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
                ));
            }

            match p.config.project.ci.as_str() {
                "github-actions" => {
                    if p.root.join(".github/workflows").is_dir() {
                        t.ok("CI workflow present (.github/workflows)")
                    } else {
                        t.warn("CI: no .github/workflows directory")
                    }
                }
                "none" => println!("  ok       CI disabled by configuration"),
                other => println!("  note     CI provider '{other}' is not inspected by PES"),
            }
            if !p.root.join(".git").exists() {
                println!("  note     not a git repository");
            }
            for ex in &p.exceptions.items {
                if app.registry.get(&ex.standard).is_none() {
                    t.warn(&format!("exception references unknown standard {}", ex.standard));
                }
            }
        }
    }

    println!("\n{}", if t.problems == 0 { "Doctor: all good".to_string() } else { format!("Doctor: {} problem(s)", t.problems) });
    Ok(if t.problems == 0 { 0 } else { 1 })
}
