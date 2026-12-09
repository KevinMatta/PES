#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Check runner: turns plugin `checks.toml` entries into findings.
//!
//! Native checks (file content, forbidden patterns, line limits, secrets, instruction sync,
//! lock validity) run in-process. `command` checks run real tools (dotnet, npx, ...) and
//! are skipped, with a note, when the tool is not installed.

mod code;
mod comments;
pub mod diff;
mod exec;
mod files;
mod secrets;
mod tools;

pub use tools::{check_tool, ToolStatus};

use pes_agents::{expected_files, AgentInput};
use pes_assets::Bundle;
use pes_core::flow;
use pes_core::{
    CheckResult, Exceptions, Finding, Level, Part, PesError, Profile, ProjectConfig, Report, Result, Severity, Status, PES_DIR, PES_VERSION,
};
use pes_plugin::{active_standards, profiles::load_profile, CheckDef, CheckKind, Phase, Plugins};
use pes_standards::Registry;
use regex::Regex;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub struct Env<'a> {
    pub bundle: &'a Bundle,
    pub registry: &'a Registry,
    pub plugins: &'a Plugins,
}

#[derive(Debug, Clone)]
pub struct LoadedProject {
    pub root: PathBuf,
    pub config: ProjectConfig,
    pub exceptions: Exceptions,
    pub profile: Profile,
    pub notes: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct RunOptions {
    /// `Fast` runs only fast checks; `Full` runs everything.
    pub phase: Phase,
    /// Restrict file checks to this path (relative to the project root).
    pub scope: Option<String>,
    pub category: Option<String>,
    pub standard: Option<String>,
    /// Fail (instead of skip) when a required tool is missing.
    pub strict_tools: bool,
}

pub fn load_project(root: &Path, bundle: &Bundle) -> Result<LoadedProject> {
    let cfg_path = root.join(PES_DIR).join("pes.toml");
    let text = std::fs::read_to_string(&cfg_path).map_err(|_| {
        PesError::msg(format!("{} not found. Is this a PES project? (run `pes create` or `pes adopt`)", cfg_path.display()))
    })?;
    let config =
        ProjectConfig::parse(&text).map_err(|e| PesError::invalid("project config", cfg_path.display().to_string(), e.to_string()))?;
    let exc_path = root.join(PES_DIR).join("exceptions.toml");
    let exceptions = match std::fs::read_to_string(&exc_path) {
        Ok(t) => Exceptions::parse(&t).map_err(|e| PesError::invalid("exceptions", exc_path.display().to_string(), e.to_string()))?,
        Err(_) => Exceptions::default(),
    };
    let base_profile = load_profile(bundle, &config.project.profile)?;
    let profile = pes_plugin::profiles::effective_profile(bundle, &base_profile, &config.project.observability)?;
    let notes = std::fs::read_to_string(root.join(PES_DIR).join("instructions").join("project.md")).ok();
    Ok(LoadedProject { root: root.to_path_buf(), config, exceptions, profile, notes })
}

fn norm(p: &str) -> String {
    p.replace('\\', "/")
}

/// Parts to scan. Projects without declared parts are treated as a single root part.
fn parts_of(project: &LoadedProject) -> Vec<Part> {
    if project.config.parts.is_empty() {
        project
            .config
            .project
            .ecosystems
            .iter()
            .map(|e| Part { plugin: e.clone(), stack: String::new(), dir: ".".into(), source: None })
            .collect()
    } else {
        project.config.parts.clone()
    }
}

pub fn run(env: &Env, project: &LoadedProject, opts: &RunOptions) -> Result<Report> {
    let mut report = Report::default();

    // Tags active for this project (ecosystem plugins + their tags).
    let mut tags: Vec<String> = Vec::new();
    for eco in &project.config.project.ecosystems {
        if let Some(p) = env.plugins.get(eco) {
            tags.extend(p.tags());
        }
    }
    let active = active_standards(env.registry, &project.profile, &tags);
    let active_ids: std::collections::BTreeSet<&str> = active.iter().map(|s| s.id.as_str()).collect();

    // `core` runs once at the project root; ecosystem plugins run per part.
    let mut jobs: Vec<(&pes_plugin::Plugin, String, Option<String>)> = Vec::new();
    if let Some(core) = env.plugins.get("core") {
        jobs.push((core, ".".into(), None));
    }
    for part in parts_of(project) {
        if let Some(p) = env.plugins.get(&part.plugin) {
            jobs.push((p, part.dir.clone(), part.source.clone()));
        }
    }

    for (plugin, dir, source) in jobs {
        let part_root = project.root.join(&dir);
        let mut file_cache: Option<Vec<String>> = None;
        for check in &plugin.checks {
            if !active_ids.contains(check.standard.as_str()) {
                continue;
            }
            if opts.phase == Phase::Fast && check.phase == Phase::Full {
                continue;
            }
            if !check.profiles.is_empty() && !check.profiles.contains(&project.config.project.profile) {
                continue;
            }
            if let Some(cat) = &opts.category {
                if env.registry.get(&check.standard).map(|s| &s.category) != Some(cat) {
                    continue;
                }
            }
            if let Some(std_id) = &opts.standard {
                if &check.standard != std_id {
                    continue;
                }
            }
            let moved = source.as_deref().map(|folder| relocated(check, folder));
            let result = run_check(env, project, opts, moved.as_ref().unwrap_or(check), &part_root, &dir, &mut file_cache)?;
            let result = apply_exceptions(project, result, &dir, &mut report.covered);
            report.results.push(result);
        }
    }
    report.tightenable = report.tightenings(&project.exceptions);
    Ok(report)
}

/// Outcome of running an external tool by name.
pub struct ToolRun {
    pub success: bool,
    pub tail: String,
}

/// Run `tool args…` in `cwd`. Errors if the tool is not installed.
pub fn run_tool(tool: &str, args: &[String], cwd: &Path, timeout_secs: u64) -> Result<ToolRun> {
    let path = tools::find(tool).ok_or_else(|| PesError::msg(format!("required tool '{tool}' is not installed")))?;
    let out = exec::run_command(&path, args, cwd, timeout_secs)?;
    Ok(ToolRun { success: out.success, tail: out.tail })
}

/// Run one check against a bare directory (used to test rules with pass/fail fixtures).
/// Project-bound kinds (instruction sync, lock) are not supported here.
pub fn check_on_dir(env: &Env, check: &CheckDef, dir: &Path) -> Result<CheckResult> {
    let config = ProjectConfig {
        pes: pes_core::project::PesSection {
            version: PES_VERSION.into(),
            standards_version: String::new(),
            template_version: String::new(),
            agents_version: String::new(),
        },
        project: pes_core::project::ProjectSection {
            name: "fixture".into(),
            profile: "fixture".into(),
            ecosystems: vec![],
            agents: vec![],
            quality: String::new(),
            security: String::new(),
            ci: String::new(),
            observability: "development".into(),
            testing: None,
        },
        plugins: Default::default(),
        parts: vec![],
    };
    let profile = Profile {
        id: "fixture".into(),
        name: "fixture".into(),
        description: String::new(),
        ecosystems: vec![],
        architecture: String::new(),
        include_categories: vec![],
        exclude_categories: vec![],
        exclude_standards: vec![],
        include_standards: vec![],
        tags: vec![],
        testing: String::new(),
        security: String::new(),
        performance: String::new(),
        documentation: vec![],
        agent_context: vec![],
    };
    let project = LoadedProject { root: dir.to_path_buf(), config, exceptions: Exceptions::default(), profile, notes: None };
    let mut cache = None;
    run_check(env, &project, &RunOptions::default(), check, dir, ".", &mut cache)
}

/// The same check reading `folder` wherever it says `src`.
fn relocated(check: &CheckDef, folder: &str) -> CheckDef {
    let folder = folder.trim_matches('/');
    let at = |glob: &mut String| {
        if let Some(rest) = glob.strip_prefix("src/") {
            *glob = format!("{folder}/{rest}");
        } else if let Some(rest) = glob.strip_prefix("{src,") {
            *glob = format!("{{{folder},{rest}");
        }
    };
    let mut check = check.clone();
    match &mut check.kind {
        CheckKind::FileContains { glob, .. } => at(glob),
        CheckKind::FeatureMap { features } => at(features),
        CheckKind::ForbidPattern { glob, exclude, .. }
        | CheckKind::NoComments { glob, exclude }
        | CheckKind::MaxLines { glob, exclude, .. } => {
            at(glob);
            exclude.iter_mut().for_each(at);
        }
        _ => {}
    }
    check
}

fn apply_exceptions(
    project: &LoadedProject,
    mut r: CheckResult,
    part_dir: &str,
    covered_total: &mut BTreeMap<usize, usize>,
) -> CheckResult {
    let prefix = if part_dir == "." { String::new() } else { format!("{}/", norm(part_dir).trim_end_matches('/')) };
    for finding in &mut r.findings {
        finding.location = finding.location.take().map(|location| format!("{prefix}{location}"));
    }
    if r.status != Status::Failed {
        return r;
    }
    let mut remaining = Vec::new();
    let mut reasons = Vec::new();
    let mut covered: BTreeMap<usize, usize> = BTreeMap::new();
    for f in r.findings.drain(..) {
        let path = f.location.as_deref().map(|loc| loc.split(':').next().unwrap_or(loc));
        match project.exceptions.position(&r.standard, &r.check, path) {
            Some(index) => {
                *covered.entry(index).or_default() += 1;
                reasons.push(project.exceptions.items[index].reason.clone());
            }
            None => remaining.push(f),
        }
    }
    for (&index, &count) in &covered {
        *covered_total.entry(index).or_default() += count;
        let entry = &project.exceptions.items[index];
        if let Some(max) = entry.max.filter(|max| count > *max) {
            remaining.push(Finding {
                standard: r.standard.clone(),
                check: r.check.clone(),
                severity: Severity::Error,
                message: format!("{count} findings, the baseline allows {max}: {} new.", count - max),
                fix: Some("Fix the new findings; the baseline only goes down (`pes ratchet` lowers it after you fix old ones).".into()),
                location: entry.paths.first().cloned(),
                detail: None,
            });
        }
    }
    if remaining.is_empty() && !reasons.is_empty() {
        r.status = Status::Exempt;
        r.note = Some(format!("exempt: {}", reasons[0]));
    }
    r.findings = remaining;
    r
}

fn feature_map_problems(check: &CheckDef, part_root: &Path, pages: &[String]) -> Vec<Finding> {
    let problem = |location: &str, detail: String| finding(check, Some(location.to_string()), Some(detail));
    let flows = match flow::load(part_root) {
        Ok(flows) => flows,
        Err(error) => return vec![problem(flow::FLOWS_DIR, error)],
    };
    if pages.is_empty() && flows.is_empty() {
        return Vec::new();
    }
    let mut findings: Vec<Finding> = pages
        .iter()
        .filter(|page| !flow::covers(&flows, page))
        .map(|page| problem(page, "no flow has a `code:` line for it".into()))
        .collect();
    findings.extend(
        flows
            .iter()
            .filter(|f| !part_root.join(&f.code).exists())
            .map(|f| problem(&format!("{}/{}.flow", flow::FLOWS_DIR, f.name), format!("`code: {}` does not exist", f.code))),
    );
    let current = std::fs::read_to_string(part_root.join(flow::MAP_FILE)).unwrap_or_default().replace("\r\n", "\n");
    if current != flow::render_map(&flows) {
        findings.push(problem(flow::MAP_FILE, "out of date: run `pes flow map`".into()));
    }
    findings
}

fn finding(check: &CheckDef, location: Option<String>, detail: Option<String>) -> Finding {
    Finding {
        standard: check.standard.clone(),
        check: check.id.clone(),
        severity: check.severity,
        message: check.message.clone(),
        fix: check.fix.clone(),
        location,
        detail,
    }
}

fn result(check: &CheckDef, status: Status, findings: Vec<Finding>, note: Option<String>) -> CheckResult {
    CheckResult { check: check.id.clone(), standard: check.standard.clone(), status, findings, note }
}

fn done(check: &CheckDef, findings: Vec<Finding>) -> CheckResult {
    let status = if findings.is_empty() { Status::Passed } else { Status::Failed };
    // A warning-severity check never fails the run.
    let status = if status == Status::Failed && check.severity != Severity::Error { Status::Passed } else { status };
    result(check, status, findings, None)
}

fn run_check(
    env: &Env,
    project: &LoadedProject,
    opts: &RunOptions,
    check: &CheckDef,
    part_root: &Path,
    part_dir: &str,
    cache: &mut Option<Vec<String>>,
) -> Result<CheckResult> {
    let scoped_files = |cache: &mut Option<Vec<String>>| -> Vec<String> {
        let all = cache.get_or_insert_with(|| files::list_files(part_root)).clone();
        match &opts.scope {
            None => all,
            Some(scope) => {
                let scope = norm(scope);
                let scope = scope.trim_end_matches('/');
                let part_prefix = if part_dir == "." { String::new() } else { format!("{}/", norm(part_dir).trim_end_matches('/')) };
                all.into_iter()
                    .filter(|rel| {
                        let full = format!("{part_prefix}{rel}");
                        full == scope || full.starts_with(&format!("{scope}/"))
                    })
                    .collect()
            }
        }
    };

    match &check.kind {
        CheckKind::FileExists { paths } => {
            if opts.scope.is_some() {
                return Ok(result(check, Status::Skipped, vec![], Some("not file-scoped".into())));
            }
            let found = paths.iter().any(|p| part_root.join(p).exists());
            let f = if found { vec![] } else { vec![finding(check, Some(paths.join(" | ")), None)] };
            Ok(done(check, f))
        }
        CheckKind::FileContains { glob, pattern, any } => {
            let re = compile(pattern)?;
            let matcher = files::glob(glob)?;
            let files = scoped_files(cache);
            let matched: Vec<&String> = files.iter().filter(|f| matcher.is_match(f.as_str())).collect();
            if matched.is_empty() {
                return Ok(if opts.scope.is_some() {
                    result(check, Status::Skipped, vec![], Some("no matching file in scope".into()))
                } else {
                    done(check, vec![finding(check, Some(glob.clone()), Some("no file matches".into()))])
                });
            }
            let mut findings = Vec::new();
            for rel in matched {
                let text = std::fs::read_to_string(part_root.join(rel)).unwrap_or_default();
                if !re.is_match(&text) {
                    findings.push(finding(check, Some(rel.clone()), Some(format!("missing pattern: {pattern}"))));
                } else if *any {
                    return Ok(done(check, Vec::new()));
                }
            }
            Ok(done(check, findings))
        }
        CheckKind::FeatureMap { features } => {
            if opts.scope.is_some() {
                return Ok(result(check, Status::Skipped, vec![], Some("not file-scoped".into())));
            }
            let matcher = files::glob(features)?;
            let pages: Vec<String> = scoped_files(cache).into_iter().filter(|f| matcher.is_match(f.as_str())).collect();
            Ok(done(check, feature_map_problems(check, part_root, &pages)))
        }
        CheckKind::NoComments { glob, exclude } => {
            let matcher = files::glob(glob)?;
            let excluded = exclude.iter().map(|e| files::glob(e)).collect::<Result<Vec<_>>>()?;
            let mut findings = Vec::new();
            for rel in scoped_files(cache) {
                if !matcher.is_match(rel.as_str()) || excluded.iter().any(|e| e.is_match(rel.as_str())) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(part_root.join(&rel)) else { continue };
                for line in comments::banned_in_csharp(&text) {
                    findings.push(finding(check, Some(format!("{rel}:{line}")), None));
                }
            }
            Ok(done(check, findings))
        }
        CheckKind::ForbidPattern { glob, pattern, exclude, code_only } => {
            let re = compile(pattern)?;
            let matcher = files::glob(glob)?;
            let excl = files::globs(exclude)?;
            let mut findings = Vec::new();
            for rel in scoped_files(cache) {
                if !matcher.is_match(rel.as_str()) || excl.is_match(rel.as_str()) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(part_root.join(&rel)) else { continue };
                let searched = if *code_only { code::production_code(&rel, &text) } else { None };
                for (i, (line, original)) in searched.as_deref().unwrap_or(&text).lines().zip(text.lines()).enumerate() {
                    if re.is_match(line) {
                        findings.push(finding(check, Some(format!("{rel}:{}", i + 1)), Some(original.trim().chars().take(160).collect())));
                    }
                }
            }
            Ok(done(check, findings))
        }
        CheckKind::MaxLines { glob, max, exclude } => {
            let matcher = files::glob(glob)?;
            let excl = files::globs(exclude)?;
            let mut findings = Vec::new();
            for rel in scoped_files(cache) {
                if !matcher.is_match(rel.as_str()) || excl.is_match(rel.as_str()) {
                    continue;
                }
                let Ok(text) = std::fs::read_to_string(part_root.join(&rel)) else { continue };
                let n = text.lines().count();
                if n > *max {
                    findings.push(finding(check, Some(rel.clone()), Some(format!("{n} lines (max {max})"))));
                }
            }
            Ok(done(check, findings))
        }
        CheckKind::Command { run, tool, cwd, timeout_secs } => {
            if opts.scope.is_some() {
                return Ok(result(check, Status::Skipped, vec![], Some("command checks are project-wide; skipped in scoped run".into())));
            }
            let Some(path) = tools::find(tool) else {
                let note = format!("tool '{tool}' not found");
                return Ok(if opts.strict_tools {
                    done(check, vec![finding(check, None, Some(note))])
                } else {
                    result(check, Status::Skipped, vec![], Some(note))
                });
            };
            let dir = match cwd {
                Some(c) => part_root.join(c),
                None => part_root.to_path_buf(),
            };
            let out = exec::run_command(&path, &run[1.min(run.len())..], &dir, timeout_secs.unwrap_or(600))?;
            if out.success {
                return Ok(done(check, vec![]));
            }
            match tools::missing_program(&out.tail) {
                Some(program) if !opts.strict_tools => {
                    let note = format!("'{program}' is not installed in this project; install it to run this check");
                    Ok(result(check, Status::Skipped, vec![], Some(note)))
                }
                _ => Ok(done(check, vec![finding(check, None, Some(out.tail))])),
            }
        }
        CheckKind::NoSecrets => {
            let mut findings = Vec::new();
            for rel in scoped_files(cache) {
                for (line, what) in secrets::scan_file(&part_root.join(&rel)) {
                    findings.push(finding(check, Some(format!("{rel}:{line}")), Some(what)));
                }
            }
            Ok(done(check, findings))
        }
        CheckKind::InstructionsSync => {
            if opts.scope.is_some() {
                return Ok(result(check, Status::Skipped, vec![], Some("not file-scoped".into())));
            }
            let input = AgentInput {
                bundle: env.bundle,
                registry: env.registry,
                plugins: env.plugins,
                config: &project.config,
                profile: &project.profile,
                project_notes: project.notes.as_deref(),
            };
            let expected = expected_files(&input)?;
            let mut findings = Vec::new();
            for (rel, want) in expected {
                match std::fs::read(project.root.join(&rel)) {
                    Ok(have) if have == want => {}
                    Ok(_) => findings.push(finding(check, Some(rel), Some("out of date".into()))),
                    Err(_) => findings.push(finding(check, Some(rel), Some("missing".into()))),
                }
            }
            Ok(done(check, findings))
        }
        CheckKind::LockValid => Ok(done(check, lock_findings(check, project))),
        CheckKind::DocsBaseline => {
            let mut findings = Vec::new();
            if !project.root.join("README.md").exists() {
                findings.push(finding(check, Some("README.md".into()), Some("missing".into())));
            }
            if !project.root.join("docs").join("adr").is_dir() {
                findings.push(finding(check, Some("docs/adr".into()), Some("missing directory".into())));
            }
            Ok(done(check, findings))
        }
    }
}

fn compile(pattern: &str) -> Result<Regex> {
    Regex::new(pattern).map_err(|e| PesError::msg(format!("invalid regex '{pattern}': {e}")))
}

fn lock_findings(check: &CheckDef, project: &LoadedProject) -> Vec<Finding> {
    let mut out = Vec::new();
    let installed = semver::Version::parse(PES_VERSION).ok();
    let recorded = semver::Version::parse(&project.config.pes.version).ok();
    match (installed, recorded) {
        (Some(i), Some(r)) if r.major > i.major || (r.major == i.major && r.minor > i.minor) => out.push(finding(
            check,
            Some(format!("{PES_DIR}/pes.toml")),
            Some(format!("project was generated by PES {r}, installed is {i}; upgrade PES")),
        )),
        (_, None) => out.push(finding(check, Some(format!("{PES_DIR}/pes.toml")), Some("pes.version is not SemVer".into()))),
        _ => {}
    }
    for part in &project.config.parts {
        if !project.root.join(&part.dir).is_dir() {
            out.push(finding(check, Some(part.dir.clone()), Some("declared part directory is missing".into())));
        }
    }
    out
}

/// Names for severity-level reporting helpers used by the CLI.
pub fn level_of(env: &Env, standard: &str) -> Option<Level> {
    env.registry.get(standard).map(|s| s.level)
}
