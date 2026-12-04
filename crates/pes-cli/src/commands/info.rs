use crate::app::App;
use crate::cli::InfoArgs;
use anyhow::{bail, Result};
use pes_core::PES_VERSION;
use pes_plugin::profiles::{all_profiles, composites};
use pes_standards::STANDARDS_VERSION;

pub fn run(app: &App, a: InfoArgs) -> Result<i32> {
    match a.topic.as_deref() {
        None => {
            println!("PES {PES_VERSION}");
            println!(
                "standards catalogue {STANDARDS_VERSION}: {} standards in {} categories",
                app.registry.len(),
                app.registry.categories().len()
            );
            println!(
                "plugins: {}",
                app.plugins.all().map(|p| format!("{} {}", p.manifest.id, p.manifest.version)).collect::<Vec<_>>().join(", ")
            );
            println!("agents: {}", pes_agents::KNOWN_AGENTS.join(", "));
            println!(
                "content source: {}",
                match std::env::var("PES_HOME") {
                    Ok(h) => format!("PES_HOME={h}"),
                    Err(_) => "embedded".into(),
                }
            );
            println!("\nTopics: pes info profiles | stacks | plugins | agents");
        }
        Some("profiles") => {
            for p in all_profiles(&app.bundle)? {
                println!(
                    "{:<20} {}\n{:<20} architecture: {} · testing: {} · security: {} · performance: {}",
                    p.id, p.description, "", p.architecture, p.testing, p.security, p.performance
                );
            }
        }
        Some("stacks") => {
            for p in app.plugins.all() {
                for s in &p.manifest.stacks {
                    println!("{:<16} {} (profiles: {}; default {})", s.id, s.description, s.profiles.join(", "), s.default_profile);
                }
            }
            for c in composites(&app.bundle)? {
                println!("{:<16} {} (default profile {})", c.id, c.description, c.default_profile);
            }
        }
        Some("plugins") => {
            for p in app.plugins.all() {
                println!("{} {} ({}), {} checks", p.manifest.id, p.manifest.version, p.manifest.kind, p.checks.len());
                for t in &p.manifest.tools {
                    println!("    tool: {} - {}", t.name, t.purpose);
                }
            }
        }
        Some("packs") => {
            if app.bundle.packs().is_empty() {
                println!("no packs loaded (set PES_PACKS or add directories under ~/.pes/packs/)");
            }
            for p in app.bundle.packs() {
                println!("{} ({} files) {}\n    {}", p.name, p.files, p.path, p.description);
            }
        }
        Some("agents") => {
            for a in pes_agents::KNOWN_AGENTS {
                println!("{a}");
            }
        }
        Some(other) => bail!("unknown topic '{other}' (profiles, stacks, plugins, agents, packs)"),
    }
    Ok(0)
}
