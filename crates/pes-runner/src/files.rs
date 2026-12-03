use globset::{Glob, GlobSet, GlobSetBuilder};
use pes_core::{PesError, Result};
use std::path::Path;

/// Project-relative file paths (forward slashes), honouring .gitignore and skipping build output.
pub fn list_files(root: &Path) -> Vec<String> {
    pes_core::fs::list_files(root)
}

pub fn glob(pattern: &str) -> Result<GlobSet> {
    globs(&[pattern.to_string()])
}

pub fn globs(patterns: &[String]) -> Result<GlobSet> {
    let mut b = GlobSetBuilder::new();
    for p in patterns {
        b.add(Glob::new(p).map_err(|e| PesError::msg(format!("invalid glob '{p}': {e}")))?);
    }
    b.build().map_err(|e| PesError::msg(e.to_string()))
}
