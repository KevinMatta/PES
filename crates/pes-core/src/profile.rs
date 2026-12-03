use serde::{Deserialize, Serialize};

/// A project profile (`profiles/*.toml`): which standards and tooling a kind of project inherits.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Profile {
    pub id: String,
    pub name: String,
    pub description: String,
    /// Ecosystem plugin ids this profile is built from (e.g. `dotnet`, `angular`).
    pub ecosystems: Vec<String>,
    pub architecture: String,
    /// Categories of standards included (`*` = all categories).
    #[serde(default)]
    pub include_categories: Vec<String>,
    /// Categories explicitly excluded to avoid enterprise ceremony in small projects.
    #[serde(default)]
    pub exclude_categories: Vec<String>,
    /// Standard ids explicitly excluded.
    #[serde(default)]
    pub exclude_standards: Vec<String>,
    /// Contextual standards this profile opts into (contextual ones are off by default).
    #[serde(default)]
    pub include_standards: Vec<String>,
    /// Extra tags that activate standards with matching `applies_to` (e.g. `api`, `frontend`).
    #[serde(default)]
    pub tags: Vec<String>,
    pub testing: String,
    pub security: String,
    pub performance: String,
    #[serde(default)]
    pub documentation: Vec<String>,
    #[serde(default)]
    pub agent_context: Vec<String>,
}
