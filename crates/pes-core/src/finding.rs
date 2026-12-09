use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// One concrete problem. `message` and `fix` are written for an agent to act on.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Finding {
    pub standard: String,
    pub check: String,
    pub severity: Severity,
    pub message: String,
    pub fix: Option<String>,
    /// `path` or `path:line`.
    pub location: Option<String>,
    /// Extra evidence, e.g. the tail of a failing command's output.
    #[serde(default)]
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Passed,
    Failed,
    /// Covered by a documented exemption.
    Exempt,
    /// Not run (tool missing, not applicable, wrong phase).
    Skipped,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckResult {
    pub check: String,
    pub standard: String,
    pub status: Status,
    pub findings: Vec<Finding>,
    pub note: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Report {
    pub results: Vec<CheckResult>,
    /// Findings each exception (by index in `exceptions.toml`) covered in this run.
    #[serde(default)]
    pub covered: std::collections::BTreeMap<usize, usize>,
    /// Baseline entries that now cover fewer findings than they allow.
    #[serde(default)]
    pub tightenable: Vec<Tightening>,
}

/// A baseline entry that can shrink: the ratchet only moves down.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tightening {
    pub index: usize,
    pub standard: String,
    pub check: Option<String>,
    pub from: usize,
    pub to: usize,
}

impl Report {
    pub fn count(&self, s: Status) -> usize {
        self.results.iter().filter(|r| r.status == s).count()
    }
    pub fn errors(&self) -> usize {
        self.findings().filter(|f| f.severity == Severity::Error).count()
    }
    pub fn warnings(&self) -> usize {
        self.findings().filter(|f| f.severity == Severity::Warning).count()
    }
    pub fn findings(&self) -> impl Iterator<Item = &Finding> {
        self.results.iter().flat_map(|r| r.findings.iter())
    }
    /// Entries of the baseline that cover fewer findings than they allow. Only entries whose
    /// check ran in this report are judged, so a fast run never flags a full-phase entry.
    pub fn tightenings(&self, exceptions: &crate::Exceptions) -> Vec<Tightening> {
        let mut out = Vec::new();
        for (index, e) in exceptions.items.iter().enumerate() {
            let Some(max) = e.max else { continue };
            let ran = self.results.iter().any(|r| r.status != Status::Skipped && exceptions.speaks_of(index, &r.standard, &r.check));
            let now = self.covered.get(&index).copied().unwrap_or(0);
            if ran && now < max {
                out.push(Tightening { index, standard: e.standard.clone(), check: e.check.clone(), from: max, to: now });
            }
        }
        out
    }

    /// A report is green when there are no failed checks.
    pub fn ok(&self) -> bool {
        self.count(Status::Failed) == 0
    }
}
