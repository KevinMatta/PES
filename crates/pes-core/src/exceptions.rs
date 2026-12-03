use serde::{Deserialize, Serialize};

/// A justified deviation recorded in `.pes/exceptions.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exception {
    pub standard: String,
    /// Glob patterns the exception covers; empty = whole project.
    #[serde(default)]
    pub paths: Vec<String>,
    pub reason: String,
    pub date: String,
    /// Optional ADR reference, e.g. `docs/adr/0003-...md`.
    #[serde(default)]
    pub adr: Option<String>,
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

    /// Exception that covers a whole-project failure of this standard, if any.
    pub fn for_standard(&self, standard: &str) -> Option<&Exception> {
        self.items.iter().find(|e| e.standard == standard && e.paths.is_empty())
    }

    /// Exception that covers this standard at `path`.
    pub fn covers(&self, standard: &str, path: &str) -> Option<&Exception> {
        let norm = path.replace('\\', "/");
        self.items.iter().find(|e| {
            e.standard == standard
                && (e.paths.is_empty()
                    || e.paths.iter().any(|p| globset::Glob::new(p).map(|g| g.compile_matcher().is_match(&norm)).unwrap_or(false)))
        })
    }
}
