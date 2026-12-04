use crate::app::App;
use crate::cli::{SkillsAction, SkillsArgs};
use anyhow::{bail, Result};
use pes_agents::external::{self, Status};
use pes_runner::load_project;

pub fn run(app: &App, a: SkillsArgs) -> Result<i32> {
    let (path, only, force) = match &a.action {
        SkillsAction::List { path } => (path.clone(), None, false),
        SkillsAction::Install { id, path, force } => (path.clone(), id.clone(), *force),
    };
    let project = load_project(&path, &app.bundle)?;
    let all = external::load(&app.bundle)?;
    let mut wanted = external::applicable(&all, &project.config.project.ecosystems);
    if let Some(id) = &only {
        wanted.retain(|s| &s.id == id);
        if wanted.is_empty() {
            bail!("no external skill '{id}' applies to this project (see `pes skills list`)");
        }
    }
    let dirs = pes_agents::skill_dirs(&project.config.project.agents);
    let installing = matches!(a.action, SkillsAction::Install { .. });
    let mut problems = 0;
    for skill in wanted {
        let state = external::status(skill, &project.root, &dirs);
        if !installing {
            let label = match &state {
                Status::Missing => "missing".to_string(),
                Status::Current => "installed".to_string(),
                Status::Outdated(rev) => format!("outdated (installed {})", &rev[..rev.len().min(7)]),
                Status::Unmanaged => "present, not installed by PES".to_string(),
            };
            println!("{:<28} {:<10} {label}\n    {}", skill.id, skill.license, skill.purpose);
            continue;
        }
        if state == Status::Current {
            println!("{}: already at {}", skill.id, &skill.rev[..7]);
            continue;
        }
        match external::install(skill, &project.root, &dirs, force) {
            Ok(written) if written.is_empty() => {
                problems += 1;
                println!("{}: kept the existing directory (not installed by PES); use --force to replace it", skill.id);
            }
            Ok(written) => println!("{}: installed {} at {} ({} location(s))", skill.id, skill.license, &skill.rev[..7], written.len()),
            Err(e) => {
                problems += 1;
                println!("{}: {e}", skill.id);
            }
        }
    }
    Ok(i32::from(problems > 0))
}
