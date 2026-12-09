use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// Directory (relative to the project root) holding PES state.
pub const PES_DIR: &str = ".pes";

/// `.pes/pes.toml`: what a project adopted and at which versions.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectConfig {
    pub pes: PesSection,
    pub project: ProjectSection,
    #[serde(default)]
    pub plugins: BTreeMap<String, String>,
    /// Sub-projects (one per ecosystem). A single-stack project has one part with dir ".".
    #[serde(default, rename = "part")]
    pub parts: Vec<Part>,
}

/// One generated sub-project and where it lives relative to the project root.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Part {
    pub plugin: String,
    pub stack: String,
    pub dir: String,
    /// Folder that holds the code when it is not `src/`; the rules read it in place of `src/`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PesSection {
    /// PES CLI version that generated/updated the project.
    pub version: String,
    pub standards_version: String,
    pub template_version: String,
    pub agents_version: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProjectSection {
    pub name: String,
    pub profile: String,
    pub ecosystems: Vec<String>,
    #[serde(default)]
    pub agents: Vec<String>,
    #[serde(default = "default_quality")]
    pub quality: String,
    #[serde(default = "default_security")]
    pub security: String,
    #[serde(default = "default_ci")]
    pub ci: String,
    /// Observability profile id (see `profiles/observability.toml`): development, production,
    /// high-performance, high-reliability.
    #[serde(default = "default_observability")]
    pub observability: String,
    /// Optional testing-strategy note overriding the profile's default in generated instructions.
    #[serde(default)]
    pub testing: Option<String>,
}

fn default_observability() -> String {
    "development".into()
}
fn default_quality() -> String {
    "standard".into()
}
fn default_security() -> String {
    "baseline".into()
}
fn default_ci() -> String {
    "github-actions".into()
}

impl ProjectConfig {
    pub fn parse(text: &str) -> Result<Self, toml::de::Error> {
        toml::from_str(text)
    }
    pub fn to_toml(&self) -> Result<String, toml::ser::Error> {
        toml::to_string_pretty(self)
    }
}
