#![cfg_attr(test, allow(clippy::unwrap_used, clippy::expect_used))]
//! Standards registry: loads `standards/**/*.md` (TOML front matter between `+++` lines,
//! Markdown body) and validates them against the PES standard schema.

use pes_assets::Bundle;
use pes_core::{Level, PesError, Result, Standard};
use std::collections::BTreeMap;

/// Version of the standards catalogue. Bump per the governance rules (SemVer).
pub const STANDARDS_VERSION: &str = "0.1.0";

#[derive(Debug, Clone, Default)]
pub struct Registry {
    standards: BTreeMap<String, Standard>,
}

/// Split `+++\n<toml>\n+++\n<body>` into `(toml, body)`.
pub fn split_front_matter(text: &str) -> Option<(&str, &str)> {
    let text = text.trim_start_matches('\u{feff}');
    let rest = text.strip_prefix("+++")?;
    let rest = rest.strip_prefix("\r\n").or_else(|| rest.strip_prefix('\n'))?;
    let end = rest.find("\n+++")?;
    let front = &rest[..end];
    let after = &rest[end + 4..];
    let body = after.strip_prefix("\r\n").or_else(|| after.strip_prefix('\n')).unwrap_or(after);
    Some((front, body))
}

pub fn parse_standard(path: &str, text: &str) -> Result<Standard> {
    let (front, body) = split_front_matter(text).ok_or_else(|| PesError::invalid("standard", path, "missing +++ TOML front matter"))?;
    let mut s: Standard = toml::from_str(front).map_err(|e| PesError::invalid("standard", path, e.to_string()))?;
    s.body = body.trim().to_string();
    s.path = path.to_string();
    Ok(s)
}

impl Registry {
    pub fn from_bundle(bundle: &Bundle) -> Result<Self> {
        let mut reg = Registry::default();
        for (path, bytes) in bundle.files_under("standards/") {
            if !path.ends_with(".md") || path.ends_with("README.md") {
                continue;
            }
            let text = std::str::from_utf8(bytes).map_err(|e| PesError::invalid("standard", path, e.to_string()))?;
            let s = parse_standard(path, text)?;
            if let Some(prev) = reg.standards.insert(s.id.clone(), s) {
                return Err(PesError::invalid("standard", path, format!("duplicate id {}", prev.id)));
            }
        }
        Ok(reg)
    }

    pub fn get(&self, id: &str) -> Option<&Standard> {
        self.standards.get(id)
    }

    pub fn all(&self) -> impl Iterator<Item = &Standard> {
        self.standards.values()
    }

    pub fn len(&self) -> usize {
        self.standards.len()
    }

    pub fn is_empty(&self) -> bool {
        self.standards.is_empty()
    }

    pub fn categories(&self) -> Vec<String> {
        let mut c: Vec<String> = self.standards.values().map(|s| s.category.clone()).collect();
        c.sort();
        c.dedup();
        c
    }

    /// Schema validation. Returns every problem found (empty = valid).
    pub fn validate(&self) -> Vec<String> {
        let mut problems = Vec::new();
        for s in self.standards.values() {
            let at = |m: &str| format!("{} ({}): {m}", s.id, s.path);
            if !valid_id(&s.id) {
                problems.push(at("id must match <OWNER>-<CAT>-<NNN>"));
            }
            if semver::Version::parse(&s.version).is_err() {
                problems.push(at("version is not valid SemVer"));
            }
            if s.summary.trim().is_empty() {
                problems.push(at("summary is empty"));
            }
            if !has_section(&s.body, "Rationale") {
                problems.push(at("body needs a '## Rationale' section"));
            }
            if s.level == Level::Mandatory {
                if !has_section(&s.body, "Correct") {
                    problems.push(at("mandatory standard needs a '## Correct' example"));
                }
                if !has_section(&s.body, "Incorrect") {
                    problems.push(at("mandatory standard needs a '## Incorrect' example"));
                }
                if s.exceptions.is_none() {
                    problems.push(at("mandatory standard must state `exceptions` (use \"none\")"));
                }
            }
        }
        problems
    }
}

fn has_section(body: &str, name: &str) -> bool {
    body.lines().any(|l| {
        let t = l.trim_start_matches('#').trim();
        l.starts_with('#') && t.eq_ignore_ascii_case(name)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "+++\nid = \"PES-CLEAN-001\"\nname = \"Guard clauses\"\ncategory = \"clean-code\"\nlevel = \"mandatory\"\nlayer = \"static\"\nsummary = \"s\"\nversion = \"1.0.0\"\nexceptions = \"none\"\n+++\n## Rationale\nr\n## Correct\nc\n## Incorrect\ni\n";

    #[test]
    fn parses_front_matter_and_body() {
        let s = parse_standard("standards/x.md", SAMPLE).unwrap();
        assert_eq!(s.id, "PES-CLEAN-001");
        assert_eq!(s.level, Level::Mandatory);
        assert!(s.body.starts_with("## Rationale"));
    }

    #[test]
    fn rejects_missing_front_matter() {
        assert!(parse_standard("x.md", "# no front matter").is_err());
    }

    #[test]
    fn validation_flags_missing_examples() {
        let text = SAMPLE.replace("## Correct\nc\n## Incorrect\ni\n", "");
        let s = parse_standard("x.md", &text).unwrap();
        let mut reg = Registry::default();
        reg.standards.insert(s.id.clone(), s);
        let problems = reg.validate();
        assert_eq!(problems.len(), 2, "{problems:?}");
    }

    #[test]
    fn valid_standard_has_no_problems() {
        let s = parse_standard("x.md", SAMPLE).unwrap();
        let mut reg = Registry::default();
        reg.standards.insert(s.id.clone(), s);
        assert!(reg.validate().is_empty());
    }
}

/// `PES-<CAT>-<NNN>`: CAT is 2-8 uppercase letters, NNN is three digits.
fn valid_id(id: &str) -> bool {
    let mut parts = id.split('-');
    let (Some(owner), Some(cat), Some(num), None) = (parts.next(), parts.next(), parts.next(), parts.next()) else {
        return false;
    };
    // `PES` is this catalogue; a pack uses the prefix of its own organisation.
    let letters = |text: &str| (2..=8).contains(&text.len()) && text.chars().all(|c| c.is_ascii_uppercase());
    letters(owner) && letters(cat) && num.len() == 3 && num.chars().all(|c| c.is_ascii_digit())
}

#[cfg(test)]
mod id_tests {
    use super::valid_id;

    #[test]
    fn id_format() {
        assert!(valid_id("PES-CPLX-001"));
        assert!(valid_id("ACME-DB-001"));
        assert!(!valid_id("PES-C-001"));
        assert!(!valid_id("PES-CPLX-1"));
        assert!(!valid_id("acme-CPLX-001"));
        assert!(!valid_id("PES-CPLX-001-X"));
    }
}
