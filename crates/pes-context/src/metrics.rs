//! Token and effort metrics. Only values supplied by the caller are stored; PES never
//! estimates tokens or cost. Missing values stay missing and are reported as "n/a".

use pes_core::{PesError, Result, PES_DIR};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Record {
    pub agent: String,
    pub task: String,
    /// Unix seconds when recorded.
    pub recorded_at: u64,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,
    /// USD as reported by the provider; never estimated here.
    pub cost_usd: Option<f64>,
    pub tool_calls: Option<u64>,
    pub context_files: Option<u64>,
    pub retries: Option<u64>,
    pub duration_secs: Option<u64>,
    pub human_interventions: Option<u64>,
    pub accepted: Option<bool>,
    pub rework: Option<bool>,
}

pub fn store_path(root: &Path) -> PathBuf {
    root.join(PES_DIR).join("metrics.jsonl")
}

pub fn append(root: &Path, mut rec: Record) -> Result<()> {
    rec.recorded_at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let path = store_path(root);
    if let Some(p) = path.parent() {
        std::fs::create_dir_all(p).map_err(|e| PesError::io(p.display().to_string(), e))?;
    }
    let line = serde_json::to_string(&rec).map_err(|e| PesError::msg(e.to_string()))?;
    let mut f =
        std::fs::OpenOptions::new().create(true).append(true).open(&path).map_err(|e| PesError::io(path.display().to_string(), e))?;
    writeln!(f, "{line}").map_err(|e| PesError::io(path.display().to_string(), e))
}

pub fn load(root: &Path) -> Result<Vec<Record>> {
    let path = store_path(root);
    let Ok(text) = std::fs::read_to_string(&path) else { return Ok(Vec::new()) };
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| PesError::invalid("metrics", path.display().to_string(), e.to_string())))
        .collect()
}

#[derive(Debug, Default, Clone, Serialize)]
pub struct Summary {
    pub tasks: usize,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub cached_tokens: Option<u64>,
    pub cost_usd: Option<f64>,
    pub tool_calls: Option<u64>,
    pub retries: Option<u64>,
    pub duration_secs: Option<u64>,
    pub human_interventions: Option<u64>,
    pub accepted: usize,
    pub with_acceptance_info: usize,
    pub rework: usize,
    /// cached / (input) when both are known for the same records.
    pub cache_ratio: Option<f64>,
}

fn add(acc: &mut Option<u64>, v: Option<u64>) {
    if let Some(v) = v {
        *acc = Some(acc.unwrap_or(0) + v);
    }
}

/// Aggregate per agent. Fields are summed only over records that provided them.
pub fn summarize(records: &[Record]) -> BTreeMap<String, Summary> {
    let mut out: BTreeMap<String, Summary> = BTreeMap::new();
    let mut cache_pairs: BTreeMap<String, (u64, u64)> = BTreeMap::new();
    for r in records {
        let s = out.entry(r.agent.clone()).or_default();
        s.tasks += 1;
        add(&mut s.input_tokens, r.input_tokens);
        add(&mut s.output_tokens, r.output_tokens);
        add(&mut s.cached_tokens, r.cached_tokens);
        add(&mut s.tool_calls, r.tool_calls);
        add(&mut s.retries, r.retries);
        add(&mut s.duration_secs, r.duration_secs);
        add(&mut s.human_interventions, r.human_interventions);
        if let Some(c) = r.cost_usd {
            s.cost_usd = Some(s.cost_usd.unwrap_or(0.0) + c);
        }
        if let Some(a) = r.accepted {
            s.with_acceptance_info += 1;
            if a {
                s.accepted += 1;
            }
        }
        if r.rework == Some(true) {
            s.rework += 1;
        }
        if let (Some(i), Some(c)) = (r.input_tokens, r.cached_tokens) {
            let e = cache_pairs.entry(r.agent.clone()).or_default();
            e.0 += i;
            e.1 += c;
        }
    }
    for (agent, (i, c)) in cache_pairs {
        if i > 0 {
            if let Some(s) = out.get_mut(&agent) {
                s.cache_ratio = Some(c as f64 / i as f64);
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_values_stay_missing() {
        let recs = vec![
            Record {
                agent: "a".into(),
                task: "t1".into(),
                input_tokens: Some(100),
                cached_tokens: Some(40),
                accepted: Some(true),
                ..Default::default()
            },
            Record { agent: "a".into(), task: "t2".into(), input_tokens: Some(50), accepted: Some(false), ..Default::default() },
            Record { agent: "b".into(), task: "t3".into(), ..Default::default() },
        ];
        let s = summarize(&recs);
        assert_eq!(s["a"].input_tokens, Some(150));
        assert_eq!(s["a"].cost_usd, None, "cost was never provided, so it must not appear");
        assert_eq!(s["a"].accepted, 1);
        assert_eq!(s["a"].with_acceptance_info, 2);
        assert_eq!(s["a"].cache_ratio, Some(0.4));
        assert_eq!(s["b"].input_tokens, None);
    }

    #[test]
    fn append_and_load_round_trip() {
        let d = tempfile::tempdir().unwrap();
        append(d.path(), Record { agent: "x".into(), task: "t".into(), output_tokens: Some(7), ..Default::default() }).unwrap();
        let loaded = load(d.path()).unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].output_tokens, Some(7));
    }
}
