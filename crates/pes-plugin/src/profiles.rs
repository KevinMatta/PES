//! Profiles and composite stacks, loaded from `profiles/`.

use pes_assets::Bundle;
use pes_core::{PesError, Profile, Result};
use serde::Deserialize;

/// A selectable `--stack` that combines several plugin stacks (e.g. `dotnet-angular`).
#[derive(Debug, Clone, Deserialize)]
pub struct Composite {
    pub id: String,
    pub description: String,
    pub default_profile: String,
    pub parts: Vec<CompositePart>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct CompositePart {
    pub stack: String,
    pub dir: String,
}

#[derive(Debug, Deserialize)]
struct CompositeFile {
    #[serde(default, rename = "composite")]
    composites: Vec<Composite>,
}

pub fn load_profile(bundle: &Bundle, id: &str) -> Result<Profile> {
    let path = format!("profiles/{id}.toml");
    let text = bundle.text(&path).ok_or_else(|| PesError::msg(format!("unknown profile '{id}' (see `pes info profiles`)")))?;
    toml::from_str(text).map_err(|e| PesError::invalid("profile", &path, e.to_string()))
}

pub fn all_profiles(bundle: &Bundle) -> Result<Vec<Profile>> {
    let mut out = Vec::new();
    for (path, _) in bundle.files_under("profiles/") {
        let Some(name) = path.strip_prefix("profiles/").and_then(|n| n.strip_suffix(".toml")) else {
            continue;
        };
        if name == "composites" || name == "observability" {
            continue;
        }
        out.push(load_profile(bundle, name)?);
    }
    Ok(out)
}

pub fn composites(bundle: &Bundle) -> Result<Vec<Composite>> {
    let path = "profiles/composites.toml";
    match bundle.text(path) {
        None => Ok(Vec::new()),
        Some(t) => {
            let f: CompositeFile = toml::from_str(t).map_err(|e| PesError::invalid("composites", path, e.to_string()))?;
            Ok(f.composites)
        }
    }
}

/// Observability profile: extra standards switched on for an environment class.
#[derive(Debug, Clone, Deserialize)]
pub struct Observability {
    pub id: String,
    pub description: String,
    #[serde(default)]
    pub include_standards: Vec<String>,
    /// Guidance written into generated instructions for this class of environment.
    pub guidance: String,
}

#[derive(Debug, Deserialize)]
struct ObservabilityFile {
    #[serde(default, rename = "observability")]
    items: Vec<Observability>,
}

pub fn observability_profiles(bundle: &Bundle) -> Result<Vec<Observability>> {
    let path = "profiles/observability.toml";
    match bundle.text(path) {
        None => Ok(Vec::new()),
        Some(t) => {
            let f: ObservabilityFile = toml::from_str(t).map_err(|e| PesError::invalid("observability", path, e.to_string()))?;
            Ok(f.items)
        }
    }
}

/// The profile with the project's observability class applied (extra standards opted in).
pub fn effective_profile(bundle: &Bundle, profile: &Profile, observability: &str) -> Result<Profile> {
    let mut p = profile.clone();
    let all = observability_profiles(bundle)?;
    if all.is_empty() {
        return Ok(p);
    }
    let Some(o) = all.iter().find(|o| o.id == observability) else {
        let known: Vec<&str> = all.iter().map(|o| o.id.as_str()).collect();
        return Err(PesError::msg(format!("unknown observability profile '{observability}' (available: {})", known.join(", "))));
    };
    for id in &o.include_standards {
        if !p.include_standards.contains(id) && !p.exclude_standards.contains(id) {
            p.include_standards.push(id.clone());
        }
    }
    Ok(p)
}

/// Cross-reference checks over profiles, stacks, composites and skills. Returns every problem.
pub fn validate_content(bundle: &Bundle, registry: &pes_standards::Registry, plugins: &crate::Plugins) -> Vec<String> {
    let mut problems = Vec::new();
    let profiles = match all_profiles(bundle) {
        Ok(p) => p,
        Err(e) => return vec![e.to_string()],
    };
    let profile_ids: Vec<&str> = profiles.iter().map(|p| p.id.as_str()).collect();
    for p in &profiles {
        for id in p.include_standards.iter().chain(&p.exclude_standards) {
            if registry.get(id).is_none() {
                problems.push(format!("profile {} references unknown standard {id}", p.id));
            }
        }
        for skill in &p.agent_context {
            if bundle.text(&format!("skills/{skill}/SKILL.md")).is_none() {
                problems.push(format!("profile {} references missing skill '{skill}'", p.id));
            }
        }
    }
    match observability_profiles(bundle) {
        Ok(list) => {
            for o in list {
                for id in &o.include_standards {
                    if registry.get(id).is_none() {
                        problems.push(format!("observability profile {} references unknown standard {id}", o.id));
                    }
                }
            }
        }
        Err(e) => problems.push(e.to_string()),
    }
    for plugin in plugins.all() {
        for stack in &plugin.manifest.stacks {
            let at = |m: &str| format!("stack {}: {m}", stack.id);
            if !stack.profiles.contains(&stack.default_profile) {
                problems.push(at("default_profile is not in its profiles list"));
            }
            for pr in &stack.profiles {
                if !profile_ids.contains(&pr.as_str()) {
                    problems.push(at(&format!("unknown profile '{pr}'")));
                }
            }
            if bundle.files_under(&format!("{}/{}/base/", plugin.root, stack.template)).next().is_none() {
                problems.push(at("template has no base/ directory"));
            }
            for a in &stack.architectures {
                let dir = format!("{}/{}/arch-{a}/", plugin.root, stack.template);
                let first = stack.architectures.first() == Some(a);
                if !first && bundle.files_under(&dir).next().is_none() {
                    problems.push(at(&format!("architecture '{a}' has no arch-{a}/ overlay")));
                }
            }
        }
        for pattern in &plugin.manifest.detect {
            if globset::Glob::new(pattern).is_err() {
                problems.push(format!("plugin {}: invalid detect glob '{pattern}'", plugin.manifest.id));
            }
        }
    }
    match composites(bundle) {
        Ok(list) => {
            for c in list {
                if !profile_ids.contains(&c.default_profile.as_str()) {
                    problems.push(format!("composite {}: unknown default profile '{}'", c.id, c.default_profile));
                }
                for part in &c.parts {
                    if plugins.find_stack(&part.stack).is_none() {
                        problems.push(format!("composite {}: unknown stack '{}'", c.id, part.stack));
                    }
                }
            }
        }
        Err(e) => problems.push(e.to_string()),
    }
    problems
}
