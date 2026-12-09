use serde::{Deserialize, Serialize};

/// A justified deviation recorded in `.pes/exceptions.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exception {
    pub standard: String,
    /// Restrict the exception to one check of the standard.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub check: Option<String>,
    /// Glob patterns the exception covers; empty = whole project.
    #[serde(default)]
    pub paths: Vec<String>,
    pub reason: String,
    pub date: String,
    /// Ratchet: how many findings this entry may cover. More than this fails; fewer lets
    /// `pes ratchet` lower it. Entries written by `adopt --baseline` always have one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<usize>,
    /// Optional ADR reference, e.g. `docs/adr/0003-...md`.
    #[serde(default)]
    pub adr: Option<String>,
}

impl Exception {
    fn matches(&self, standard: &str, check: &str) -> bool {
        self.standard == standard && self.check.as_deref().is_none_or(|only| only == check)
    }

    /// Whether `path` is one of the paths this exception covers.
    pub fn includes(&self, path: &str) -> bool {
        let norm = path.replace('\\', "/");
        self.paths.is_empty()
            || self.paths.iter().any(|p| globset::Glob::new(p).map(|g| g.compile_matcher().is_match(&norm)).unwrap_or(false))
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Exceptions {
    #[serde(default, rename = "exception")]
    pub items: Vec<Exception>,
}

impl Exceptions {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }

    /// Index of the exception that covers this check at `path`, or a whole-project failure when
    /// `path` is `None`.
    pub fn position(&self, standard: &str, check: &str, path: Option<&str>) -> Option<usize> {
        self.items.iter().position(|e| {
            e.matches(standard, check)
                && match path {
                    Some(path) => e.includes(path),
                    None => e.paths.is_empty(),
                }
        })
    }

    /// Whether `result` is one this exception speaks about.
    pub fn speaks_of(&self, index: usize, standard: &str, check: &str) -> bool {
        self.items.get(index).is_some_and(|e| e.matches(standard, check))
    }
}
