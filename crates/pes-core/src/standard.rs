use serde::{Deserialize, Serialize};

/// How binding a standard is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Level {
    /// Must be met; blocks build/CI when technically possible.
    Mandatory,
    /// Default; an alternative needs a documented reason.
    Recommended,
    /// Depends on domain, architecture or project needs.
    Contextual,
}

/// Trust Pyramid layer that primarily guarantees the standard (1 = strongest).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Layer {
    /// Level 1: structure makes the mistake hard to express.
    Design,
    /// Level 2: linters, analyzers, type systems, dependency rules.
    Static,
    /// Level 3: automated tests.
    Test,
    /// Level 4: runtime / formal verification.
    Runtime,
    /// Level 5: prose instructions for judgment calls only.
    Instructions,
}

/// A standard parsed from `standards/**/*.md` (TOML front matter + Markdown body).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Standard {
    pub id: String,
    pub name: String,
    pub category: String,
    pub level: Level,
    pub layer: Layer,
    pub summary: String,
    /// Ecosystem ids (or tags such as `frontend`) where it applies; `*` = all.
    #[serde(default = "default_applies")]
    pub applies_to: Vec<String>,
    pub version: String,
    #[serde(default)]
    pub tools: Vec<String>,
    #[serde(default)]
    pub references: Vec<String>,
    /// Allowed exceptions (free text). Required guidance for mandatory rules.
    #[serde(default)]
    pub exceptions: Option<String>,
    /// Why no automated check exists. Required for mandatory standards without checks.
    #[serde(default)]
    pub manual_review_reason: Option<String>,
    /// Markdown body (rationale, correct/incorrect examples). Filled by the loader.
    #[serde(skip)]
    pub body: String,
    /// Relative path inside the bundle. Filled by the loader.
    #[serde(skip)]
    pub path: String,
}

fn default_applies() -> Vec<String> {
    vec!["*".to_string()]
}

impl Standard {
    /// Whether the standard applies for any of the given context tags.
    pub fn applies_to_any(&self, tags: &[String]) -> bool {
        self.applies_to.iter().any(|a| a == "*" || tags.iter().any(|t| t == a))
    }
}
