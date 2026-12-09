#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Project generation: stack templates + profile -> files on disk.
//!
//! Template layout inside a plugin stack (`plugins/<id>/<stack.template>/`):
//! `base/` always, then `profile-<id>/` and `arch-<id>/` overlays (later wins).
//! Files ending `.jinja` are rendered (syntax `[[ var ]]` / `[% block %]` so Angular,
//! Razor and GitHub Actions `{{ }}` pass through untouched); other files are copied.
//! Path tokens `__name__`, `__Name__`, `__name_kebab__` are replaced; a `dot_` prefix
//! on a segment becomes `.` (so template `.gitignore` files do not affect this repo).

use minijinja::{context, syntax::SyntaxConfig, Environment, UndefinedBehavior};
use pes_agents::{expected_files, AgentInput, AGENTS_VERSION};
use pes_assets::Bundle;
use pes_core::{Part, PesError, Profile, ProjectConfig, Result, PES_DIR, PES_VERSION};
use pes_plugin::{
    profiles::{composites, load_profile},
    Plugins, Stack,
};
use pes_standards::{Registry, STANDARDS_VERSION};
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

pub const TEMPLATES_VERSION: &str = "0.1.0";

pub struct Request<'a> {
    pub bundle: &'a Bundle,
    pub registry: &'a Registry,
    pub plugins: &'a Plugins,
    pub name: &'a str,
    /// A plugin stack id (`dotnet-api`) or composite id (`dotnet-angular`).
    pub stack: &'a str,
    pub profile: Option<&'a str>,
    pub architecture: Option<&'a str>,
    pub agents: Vec<String>,
    pub ci: String,
    pub quality: String,
    pub security: String,
    pub observability: String,
    pub testing: Option<String>,
}

/// Everything that would be written, before touching the disk.
#[derive(Debug)]
pub struct Plan {
    pub config: ProjectConfig,
    pub profile: Profile,
    pub files: BTreeMap<String, Vec<u8>>,
}

#[derive(Debug, Clone)]
struct Names {
    raw: String,
    pascal: String,
    kebab: String,
    snake: String,
}

fn words(name: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for c in name.chars() {
        if c.is_alphanumeric() {
            if c.is_uppercase() && prev_lower && !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            prev_lower = c.is_lowercase() || c.is_ascii_digit();
            cur.push(c.to_ascii_lowercase());
        } else {
            prev_lower = false;
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

fn names(raw: &str) -> Result<Names> {
    let w = words(raw);
    if w.is_empty() || raw.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        return Err(PesError::msg(format!(
            "invalid project name '{raw}': use letters/digits, starting with a letter (e.g. MyProduct or my-product)"
        )));
    }
    let pascal = w
        .iter()
        .map(|x| {
            let mut c = x.chars();
            c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default()
        })
        .collect::<String>();
    Ok(Names { raw: raw.to_string(), pascal, kebab: w.join("-"), snake: w.join("_") })
}

fn render_path(path: &str, n: &Names) -> String {
    path.replace("__name_kebab__", &n.kebab)
        .replace("__name_snake__", &n.snake)
        .replace("__Name__", &n.pascal)
        .replace("__name__", &n.raw)
        .split('/')
        .map(|seg| seg.strip_prefix("dot_").map(|r| format!(".{r}")).unwrap_or_else(|| seg.to_string()))
        .collect::<Vec<_>>()
        .join("/")
}

fn env() -> Result<Environment<'static>> {
    let mut e = Environment::new();
    let syntax = SyntaxConfig::builder()
        .block_delimiters("[%", "%]")
        .variable_delimiters("[[", "]]")
        .comment_delimiters("[#", "#]")
        .build()
        .map_err(|e| PesError::msg(e.to_string()))?;
    e.set_syntax(syntax);
    e.set_undefined_behavior(UndefinedBehavior::Strict);
    e.set_keep_trailing_newline(true);
    Ok(e)
}

/// Render a PES document template (`[[ var ]]` syntax) with string variables.
pub fn render_doc(template: &str, vars: &[(&str, String)]) -> Result<String> {
    let map: BTreeMap<&str, &str> = vars.iter().map(|(k, v)| (*k, v.as_str())).collect();
    env()?.render_str(template, map).map_err(|e| PesError::msg(format!("template error: {e}")))
}

/// One generated sub-project: its plugin, stack and directory.
type ResolvedPart<'a> = (&'a pes_plugin::Plugin, &'a Stack, String);

/// Resolve a request into concrete parts plus the default profile id.
fn resolve_parts<'a>(req: &Request<'a>) -> Result<(Vec<ResolvedPart<'a>>, String)> {
    if let Some((p, s)) = req.plugins.find_stack(req.stack) {
        return Ok((vec![(p, s, ".".into())], s.default_profile.clone()));
    }
    let comps = composites(req.bundle)?;
    let Some(c) = comps.into_iter().find(|c| c.id == req.stack) else {
        let mut known: Vec<String> = req.plugins.all().flat_map(|p| p.manifest.stacks.iter().map(|s| s.id.clone())).collect();
        known.extend(composites(req.bundle)?.into_iter().map(|c| c.id));
        return Err(PesError::msg(format!("unknown stack '{}'. Available: {}", req.stack, known.join(", "))));
    };
    let mut parts = Vec::new();
    for cp in &c.parts {
        let (p, s) = req
            .plugins
            .find_stack(&cp.stack)
            .ok_or_else(|| PesError::msg(format!("composite '{}' references unknown stack '{}'", c.id, cp.stack)))?;
        parts.push((p, s, cp.dir.clone()));
    }
    Ok((parts, c.default_profile))
}

pub fn plan(req: &Request) -> Result<Plan> {
    let n = names(req.name)?;
    let (parts, default_profile) = resolve_parts(req)?;
    let profile_id = req.profile.map(str::to_string).unwrap_or(default_profile);
    let profile = pes_plugin::profiles::effective_profile(req.bundle, &load_profile(req.bundle, &profile_id)?, &req.observability)?;
    let multi = parts.len() > 1;

    let mut files: BTreeMap<String, Vec<u8>> = BTreeMap::new();
    let mut cfg_parts = Vec::new();
    let mut plugin_versions = BTreeMap::new();
    let mut ecosystems = Vec::new();
    let mut ci_jobs: Vec<String> = Vec::new();

    for (plugin, stack, dir) in &parts {
        // A profile may not apply to every part of a composite; fall back to the stack default.
        let part_profile = if stack.profiles.contains(&profile_id) { profile_id.clone() } else { stack.default_profile.clone() };
        // Explicit flag wins; otherwise the profile's architecture when the stack offers it; otherwise the stack's first.
        let from_profile = stack.architectures.iter().find(|a| **a == profile.architecture).cloned();
        let arch =
            req.architecture.map(str::to_string).or(from_profile).or_else(|| stack.architectures.first().cloned()).unwrap_or_default();
        if !arch.is_empty() && !stack.architectures.is_empty() && !stack.architectures.contains(&arch) && !multi {
            return Err(PesError::msg(format!(
                "architecture '{arch}' is not available for stack '{}'. Available: {}",
                stack.id,
                stack.architectures.join(", ")
            )));
        }
        let ctx = context! {
            name => n.raw.clone(),
            Name => n.pascal.clone(),
            name_kebab => n.kebab.clone(),
            name_snake => n.snake.clone(),
            profile => part_profile.clone(),
            architecture => arch.clone(),
            stack => stack.id.clone(),
            multi => multi,
            part_dir => dir.clone(),
        };
        render_template(req.bundle, &format!("{}/{}", plugin.root, stack.template), &part_profile, &arch, &ctx, &n, dir, &mut files)?;
        if let Some(snippet) = req.bundle.text(&format!("{}/ci/job.yml.jinja", plugin.root)) {
            let rendered = env()?
                .render_str(snippet, &ctx)
                .map_err(|e| PesError::invalid("template", format!("{}/ci/job.yml.jinja", plugin.root), e.to_string()))?;
            ci_jobs.push(rendered.trim_end().to_string());
        }
        cfg_parts.push(Part { plugin: plugin.manifest.id.clone(), stack: stack.id.clone(), dir: dir.clone(), source: None });
        plugin_versions.insert(plugin.manifest.id.clone(), plugin.manifest.version.clone());
        if !ecosystems.contains(&plugin.manifest.id) {
            ecosystems.push(plugin.manifest.id.clone());
        }
    }

    let agents = if req.agents.is_empty() { vec!["generic".to_string()] } else { req.agents.clone() };
    let config = ProjectConfig {
        pes: pes_core::project::PesSection {
            version: PES_VERSION.into(),
            standards_version: STANDARDS_VERSION.into(),
            template_version: TEMPLATES_VERSION.into(),
            agents_version: AGENTS_VERSION.into(),
        },
        project: pes_core::project::ProjectSection {
            name: n.raw.clone(),
            profile: profile.id.clone(),
            ecosystems,
            agents,
            quality: req.quality.clone(),
            security: req.security.clone(),
            ci: req.ci.clone(),
            observability: req.observability.clone(),
            testing: req.testing.clone(),
        },
        plugins: plugin_versions,
        parts: cfg_parts,
    };

    let content = Content { bundle: req.bundle, registry: req.registry, plugins: req.plugins };
    add_project_files(&content, &config, &profile, &n, multi, &ci_jobs, &mut files)?;
    Ok(Plan { config, profile, files })
}

#[allow(clippy::too_many_arguments)]
fn render_template(
    bundle: &Bundle,
    template_root: &str,
    profile: &str,
    arch: &str,
    ctx: &minijinja::Value,
    n: &Names,
    dir: &str,
    out: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let jinja = env()?;
    let layers = ["base".to_string(), format!("profile-{profile}"), format!("arch-{arch}")];
    let mut found_base = false;
    for layer in layers {
        let prefix = format!("{template_root}/{layer}/");
        for (path, bytes) in bundle.files_under(&prefix) {
            if layer == "base" {
                found_base = true;
            }
            let rel = &path[prefix.len()..];
            let (rel, render) = match rel.strip_suffix(".jinja") {
                Some(r) => (r, true),
                None => (rel, false),
            };
            let mut dest = render_path(rel, n);
            if dir != "." {
                dest = format!("{}/{dest}", dir.trim_end_matches('/'));
            }
            let content = if render {
                let text = std::str::from_utf8(bytes).map_err(|e| PesError::invalid("template", path, e.to_string()))?;
                jinja.render_str(text, ctx).map_err(|e| PesError::invalid("template", path, e.to_string()))?.into_bytes()
            } else {
                bytes.to_vec()
            };
            out.insert(dest, content);
        }
    }
    if !found_base {
        return Err(PesError::msg(format!("template '{template_root}' has no base/ directory")));
    }
    Ok(())
}

fn add_project_files(
    req: &Content,
    config: &ProjectConfig,
    profile: &Profile,
    n: &Names,
    multi: bool,
    ci_jobs: &[String],
    files: &mut BTreeMap<String, Vec<u8>>,
) -> Result<()> {
    let jinja = env()?;
    if config.project.ci == "github-actions" && !ci_jobs.is_empty() {
        let path = "plugins/core/templates/project/ci.yml.jinja";
        let text = req.bundle.text(path).ok_or_else(|| PesError::msg(format!("missing shared template {path}")))?;
        let body = jinja
            .render_str(text, context! { name => n.raw.clone(), jobs => ci_jobs.to_vec() })
            .map_err(|e| PesError::invalid("template", path, e.to_string()))?;
        files.insert(".github/workflows/ci.yml".to_string(), body.into_bytes());
    }
    let ctx = context! { name => n.raw.clone(), Name => n.pascal.clone(), profile => profile.id.clone() };
    let shared = [
        ("docs/adr/0001-record-architecture-decisions.md", "templates/project/adr-0001.md.jinja"),
        ("docs/adr/template.md", "templates/project/adr-template.md.jinja"),
        (".pes/exceptions.toml", "templates/project/exceptions.toml.jinja"),
        (".pes/instructions/project.md", "templates/project/project.md.jinja"),
    ];
    for (dest, src) in shared {
        // Shared project files live under plugins/core/.
        let path = format!("plugins/core/{src}");
        let text = req.bundle.text(&path).ok_or_else(|| PesError::msg(format!("missing shared template {path}")))?;
        let body = jinja.render_str(text, &ctx).map_err(|e| PesError::invalid("template", &path, e.to_string()))?;
        files.insert(dest.to_string(), body.into_bytes());
    }
    if multi {
        for (dest, src) in
            [("README.md", "templates/project/readme-multi.md.jinja"), (".gitignore", "templates/project/gitignore-multi.jinja")]
        {
            let path = format!("plugins/core/{src}");
            let text = req.bundle.text(&path).ok_or_else(|| PesError::msg(format!("missing shared template {path}")))?;
            let parts_ctx: Vec<_> = config.parts.iter().map(|p| context! { dir => p.dir.clone(), stack => p.stack.clone() }).collect();
            let ctx2 = context! { name => n.raw.clone(), Name => n.pascal.clone(), profile => profile.id.clone(), parts => parts_ctx };
            let body = jinja.render_str(text, &ctx2).map_err(|e| PesError::invalid("template", &path, e.to_string()))?;
            files.insert(dest.to_string(), body.into_bytes());
        }
    }
    let toml_text = config.to_toml().map_err(|e| PesError::msg(e.to_string()))?;
    files.insert(format!("{PES_DIR}/pes.toml"), toml_text.into_bytes());

    // Snapshot of the standards active now, so `pes update` can diff against it later.
    let mut tags: Vec<String> = Vec::new();
    for eco in &config.project.ecosystems {
        if let Some(p) = req.plugins.get(eco) {
            tags.extend(p.tags());
        }
    }
    let active = pes_plugin::active_standards(req.registry, profile, &tags);
    let lock = pes_migrate::StandardsLock::snapshot(&active).to_toml()?;
    files.insert(format!("{PES_DIR}/{}", pes_migrate::LOCK_FILE), lock.into_bytes());

    // Agent instructions derived from the canonical sources.
    let notes = files.get(".pes/instructions/project.md").and_then(|b| std::str::from_utf8(b).ok()).map(str::to_string);
    let input =
        AgentInput { bundle: req.bundle, registry: req.registry, plugins: req.plugins, config, profile, project_notes: notes.as_deref() };
    for (path, bytes) in expected_files(&input)? {
        files.insert(path, bytes);
    }
    Ok(())
}

/// Write the plan under `target`. Refuses to overwrite existing files unless `force`.
pub fn write(plan: &Plan, target: &Path, force: bool) -> Result<Vec<String>> {
    let mut written = Vec::new();
    if !force {
        for rel in plan.files.keys() {
            if target.join(rel).exists() {
                return Err(PesError::msg(format!(
                    "{} already exists; refusing to overwrite (use --force or choose an empty directory)",
                    target.join(rel).display()
                )));
            }
        }
    }
    for (rel, bytes) in &plan.files {
        let p = safe_join(target, rel)?;
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| PesError::io(parent.display().to_string(), e))?;
        }
        std::fs::write(&p, bytes).map_err(|e| PesError::io(p.display().to_string(), e))?;
        written.push(rel.clone());
    }
    Ok(written)
}

/// Join without allowing `..` or absolute components to escape `base`.
fn safe_join(base: &Path, rel: &str) -> Result<PathBuf> {
    let mut out = base.to_path_buf();
    for c in Path::new(rel).components() {
        match c {
            Component::Normal(s) => out.push(s),
            _ => return Err(PesError::msg(format!("unsafe path in template output: {rel}"))),
        }
    }
    Ok(out)
}

#[allow(clippy::items_after_test_module)]
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_variants() {
        let n = names("MyProduct").unwrap();
        assert_eq!((n.pascal.as_str(), n.kebab.as_str(), n.snake.as_str()), ("MyProduct", "my-product", "my_product"));
        let n = names("my-api").unwrap();
        assert_eq!((n.pascal.as_str(), n.kebab.as_str()), ("MyApi", "my-api"));
    }

    #[test]
    fn rejects_bad_names() {
        assert!(names("1abc").is_err());
        assert!(names("---").is_err());
    }

    #[test]
    fn path_tokens_and_dot_prefix() {
        let n = names("Shop").unwrap();
        assert_eq!(render_path("src/__Name__.Api/dot_gitignore", &n), "src/Shop.Api/.gitignore");
    }

    #[test]
    fn safe_join_blocks_traversal() {
        assert!(safe_join(Path::new("/x"), "../evil").is_err());
        assert!(safe_join(Path::new("/x"), "a/b.txt").is_ok());
    }
}

/// Content handles needed to render project-level files.
struct Content<'a> {
    bundle: &'a Bundle,
    registry: &'a Registry,
    plugins: &'a Plugins,
}

pub struct AdoptRequest<'a> {
    /// Per plugin, the folder that holds its code when it is not `src/`.
    pub sources: BTreeMap<String, String>,
    pub bundle: &'a Bundle,
    pub registry: &'a Registry,
    pub plugins: &'a Plugins,
    pub name: &'a str,
    pub profile: Option<&'a str>,
    /// Ecosystems found in the repository: `(plugin id, directory relative to the root)`.
    pub detected: Vec<(String, String)>,
    pub agents: Vec<String>,
    pub ci: String,
    pub quality: String,
    pub security: String,
    pub observability: String,
    pub testing: Option<String>,
}

/// Plan the PES files for an existing repository. Application code and templates are never
/// generated; only `.pes/`, ADR scaffolding, agent instructions and (when absent) CI.
pub fn adopt_plan(req: &AdoptRequest) -> Result<Plan> {
    if req.detected.is_empty() {
        return Err(PesError::msg("no supported ecosystem detected in this directory (see `pes info plugins`)"));
    }
    let n = names(req.name)?;
    let multi = req.detected.len() > 1;
    let mut parts = Vec::new();
    let mut ecosystems = Vec::new();
    let mut plugin_versions = BTreeMap::new();
    let mut ci_jobs = Vec::new();
    let mut default_profile = String::new();
    for (plugin_id, dir) in &req.detected {
        let plugin = req.plugins.get(plugin_id).ok_or_else(|| PesError::msg(format!("unknown plugin '{plugin_id}'")))?;
        let stack =
            plugin.manifest.stacks.first().ok_or_else(|| PesError::msg(format!("plugin '{plugin_id}' declares no stack to adopt into")))?;
        if default_profile.is_empty() {
            default_profile = stack.default_profile.clone();
        }
        let source = req.sources.get(plugin_id).cloned();
        parts.push(Part { plugin: plugin_id.clone(), stack: stack.id.clone(), dir: dir.clone(), source });
        ecosystems.push(plugin_id.clone());
        plugin_versions.insert(plugin_id.clone(), plugin.manifest.version.clone());
        if let Some(snippet) = req.bundle.text(&format!("{}/ci/job.yml.jinja", plugin.root)) {
            let ctx = context! { name => n.raw.clone(), Name => n.pascal.clone(), name_kebab => n.kebab.clone(), name_snake => n.snake.clone(),
            profile => stack.default_profile.clone(), architecture => "", stack => stack.id.clone(), multi => multi, part_dir => dir.clone() };
            let rendered = env()?
                .render_str(snippet, &ctx)
                .map_err(|e| PesError::invalid("template", format!("{}/ci/job.yml.jinja", plugin.root), e.to_string()))?;
            ci_jobs.push(rendered.trim_end().to_string());
        }
    }
    let profile_id = match req.profile {
        Some(p) => p.to_string(),
        None if multi && load_profile(req.bundle, "fullstack").is_ok() => "fullstack".to_string(),
        None => default_profile,
    };
    let profile = pes_plugin::profiles::effective_profile(req.bundle, &load_profile(req.bundle, &profile_id)?, &req.observability)?;
    let agents = if req.agents.is_empty() { vec!["generic".to_string()] } else { req.agents.clone() };
    let config = ProjectConfig {
        pes: pes_core::project::PesSection {
            version: PES_VERSION.into(),
            standards_version: STANDARDS_VERSION.into(),
            template_version: TEMPLATES_VERSION.into(),
            agents_version: AGENTS_VERSION.into(),
        },
        project: pes_core::project::ProjectSection {
            name: n.raw.clone(),
            profile: profile.id.clone(),
            ecosystems,
            agents,
            quality: req.quality.clone(),
            security: req.security.clone(),
            ci: req.ci.clone(),
            observability: req.observability.clone(),
            testing: req.testing.clone(),
        },
        plugins: plugin_versions,
        parts,
    };
    let mut files = BTreeMap::new();
    let content = Content { bundle: req.bundle, registry: req.registry, plugins: req.plugins };
    add_project_files(&content, &config, &profile, &n, multi, &ci_jobs, &mut files)?;
    Ok(Plan { config, profile, files })
}

/// Write only files that do not exist yet. Returns `(written, skipped)`.
pub fn write_missing(plan: &Plan, target: &Path) -> Result<(Vec<String>, Vec<String>)> {
    let (mut written, mut skipped) = (Vec::new(), Vec::new());
    for (rel, bytes) in &plan.files {
        let p = safe_join(target, rel)?;
        if p.exists() {
            skipped.push(rel.clone());
            continue;
        }
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent).map_err(|e| PesError::io(parent.display().to_string(), e))?;
        }
        std::fs::write(&p, bytes).map_err(|e| PesError::io(p.display().to_string(), e))?;
        written.push(rel.clone());
    }
    Ok((written, skipped))
}
