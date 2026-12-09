//! Rule tests: every native check guarding a MANDATORY standard needs a `pass` and a `fail`
//! fixture under `plugins/<id>/tests/<check-id>/{pass,fail}/`. Fixtures are real directory
//! trees; the check is executed against them and must produce the expected status.

use crate::app::App;
use anyhow::Result;
use pes_core::{Level, Status};
use pes_plugin::CheckKind;
use std::path::Path;

fn is_fixture_testable(kind: &CheckKind) -> bool {
    matches!(
        kind,
        CheckKind::FileExists { .. }
            | CheckKind::FileContains { .. }
            | CheckKind::ForbidPattern { .. }
            | CheckKind::MaxLines { .. }
            | CheckKind::FeatureMap { .. }
            | CheckKind::NoComments { .. }
            | CheckKind::NoSecrets
    )
}

fn materialize(app: &App, prefix: &str, dir: &Path) -> Result<bool> {
    let mut any = false;
    for (path, bytes) in app.bundle.files_under(prefix) {
        let rel = &path[prefix.len()..];
        if rel == ".keep" {
            any = true;
            continue;
        }
        let dest = dir.join(rel);
        if let Some(p) = dest.parent() {
            std::fs::create_dir_all(p)?;
        }
        std::fs::write(dest, bytes)?;
        any = true;
    }
    Ok(any)
}

pub fn run_fixtures(app: &App) -> Result<Vec<String>> {
    let mut problems = Vec::new();
    let env = app.env();
    for plugin in app.plugins.all() {
        for check in &plugin.checks {
            if !is_fixture_testable(&check.kind) {
                continue;
            }
            let mandatory = app.registry.get(&check.standard).map(|s| s.level) == Some(Level::Mandatory);
            for (case, want) in [("pass", Status::Passed), ("fail", Status::Failed)] {
                let prefix = format!("{}/tests/{}/{case}/", plugin.root, check.id);
                let dir = tempfile::tempdir()?;
                let present = materialize(app, &prefix, dir.path())?;
                if !present {
                    if mandatory {
                        problems.push(format!("check {} (mandatory) lacks a '{case}' fixture at {prefix}", check.id));
                    }
                    continue;
                }
                let got = pes_runner::check_on_dir(&env, check, dir.path())?;
                if got.status != want {
                    problems.push(format!("fixture '{case}' of check {} produced {:?}, expected {:?}", check.id, got.status, want));
                }
            }
        }
    }
    Ok(problems)
}
