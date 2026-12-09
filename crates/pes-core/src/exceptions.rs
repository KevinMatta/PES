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

    /// Exception that covers a whole-project failure of this check, if any.
    pub fn for_standard(&self, standard: &str, check: &str) -> Option<&Exception> {
        self.items.iter().find(|e| e.matches(standard, check) && e.paths.is_empty())
    }

    /// Exception that covers this check at `path`.
    pub fn covers(&self, standard: &str, check: &str, path: &str) -> Option<&Exception> {
        self.items.iter().find(|e| e.matches(standard, check) && e.includes(path))
    }
}
