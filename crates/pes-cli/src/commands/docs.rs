//! Commands that create documents: `spec`, `adr`, `learn`.

use crate::app::App;
use crate::cli::{AdrArgs, LearnArgs, SpecArgs};
use anyhow::{bail, Context, Result};
use pes_core::fs::{slugify, today};
use pes_generate::render_doc as render;
use std::path::Path;

const SPEC_KINDS: [&str; 6] = ["feature", "bug", "refactor", "architecture", "migration", "debt"];

fn next_number(dir: &Path, width: usize) -> usize {
    let max = std::fs::read_dir(dir)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok())
        .filter_map(|e| e.file_name().to_string_lossy().split('-').next().and_then(|n| n.parse::<usize>().ok()))
        .max()
        .unwrap_or(0);
    let _ = width;
    max + 1
}

fn write_new(path: &Path, content: &str) -> Result<()> {
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).with_context(|| format!("creating {}", p.display()))?;
    }
    if path.exists() {
        bail!("{} already exists", path.display());
    }
    std::fs::write(path, content).with_context(|| format!("writing {}", path.display()))
}

pub fn spec(app: &App, a: SpecArgs) -> Result<i32> {
    if !SPEC_KINDS.contains(&a.kind.as_str()) {
        bail!("unknown spec kind '{}' (use: {})", a.kind, SPEC_KINDS.join(", "));
    }
    let tpl =
        app.bundle.text(&format!("plugins/core/templates/specs/{}.md.jinja", a.kind)).context("spec template missing from PES content")?;
    let body = render(tpl, &[("title", a.title.clone()), ("date", today())])?;
    let dir = a.path.join("docs").join("specs");
    let n = next_number(&dir, 3);
    let file = dir.join(format!("{n:03}-{}-{}.md", a.kind, slugify(&a.title)));
    write_new(&file, &body)?;
    println!("created {}", file.display());
    Ok(0)
}

pub fn adr(app: &App, a: AdrArgs) -> Result<i32> {
    let tpl = app.bundle.text("plugins/core/templates/project/adr-new.md.jinja").context("ADR template missing from PES content")?;
    let dir = a.path.join("docs").join("adr");
    let n = next_number(&dir, 4);
    let body = render(tpl, &[("title", a.title.clone()), ("date", today()), ("number", n.to_string())])?;
    let file = dir.join(format!("{n:04}-{}.md", slugify(&a.title)));
    write_new(&file, &body)?;
    println!("created {}", file.display());
    Ok(0)
}

/// Continuous improvement: a structured proposal, not an automatic rule.
pub fn learn(app: &App, a: LearnArgs) -> Result<i32> {
    let words: Vec<String> = pes_context::task::keywords(&a.problem);
    let mut related: Vec<(usize, &pes_core::Standard)> = app
        .registry
        .all()
        .map(|s| {
            let hay = format!("{} {} {} {}", s.name, s.summary, s.category, s.body).to_lowercase();
            (words.iter().filter(|w| hay.contains(w.as_str())).count(), s)
        })
        .filter(|(n, _)| *n > 0)
        .collect();
    related.sort_by(|x, y| y.0.cmp(&x.0).then(x.1.id.cmp(&y.1.id)));
    let related_text = if related.is_empty() {
        "- none found by keyword: this may be a gap in the catalogue\n".to_string()
    } else {
        related.iter().take(6).map(|(_, s)| format!("- {} {} ({:?}, {})\n", s.id, s.name, s.level, s.layer_name())).collect::<String>()
    };
    let tpl = app.bundle.text("plugins/core/templates/project/learning.md.jinja").context("learning template missing from PES content")?;
    let body = render(tpl, &[("problem", a.problem.clone()), ("date", today()), ("related", related_text)])?;
    let dir = a.path.join(".pes").join("learning");
    let n = next_number(&dir, 3);
    let file = dir.join(format!("{n:03}-{}.md", slugify(&a.problem)));
    write_new(&file, &body)?;
    println!("created {}", file.display());
    println!("Fill in the root cause and pick the strongest prevention mechanism; do not promote it to a global rule before evaluating false positives.");
    Ok(0)
}

trait LayerName {
    fn layer_name(&self) -> String;
}

impl LayerName for pes_core::Standard {
    fn layer_name(&self) -> String {
        format!("{:?}", self.layer).to_lowercase()
    }
}
