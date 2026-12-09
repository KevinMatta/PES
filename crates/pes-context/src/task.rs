//! Task context builder: given a task description, propose the files, contracts, tests,
//! docs, standards and constraints worth reading. Output is a *candidate list with reasons*;
//! it never claims completeness, so the agent must verify by reading.

use crate::map::{FileEntry, RepoMap};
use pes_core::{Exceptions, Standard};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

#[derive(Debug, Clone, Serialize)]
pub struct Picked {
    pub path: String,
    pub reason: String,
    pub score: u32,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct TaskContext {
    pub keywords: Vec<String>,
    pub files: Vec<Picked>,
    pub dependencies: Vec<Picked>,
    pub tests: Vec<Picked>,
    pub contracts: Vec<Picked>,
    pub docs: Vec<Picked>,
    pub standards: Vec<String>,
    pub constraints: Vec<String>,
    pub suggested_commands: Vec<String>,
}

const STOP: [&str; 44] = [
    "the",
    "and",
    "for",
    "with",
    "that",
    "this",
    "from",
    "into",
    "add",
    "make",
    "new",
    "fix",
    "use",
    "when",
    "should",
    "need",
    "para",
    "con",
    "que",
    "los",
    "las",
    "una",
    "uno",
    "del",
    "por",
    "como",
    "agregar",
    "crear",
    "hacer",
    "nuevo",
    "nueva",
    "implement",
    "implementar",
    "update",
    "change",
    "cambiar",
    "feature",
    "bug",
    "support",
    "file",
    "files",
    "code",
    "all",
    "not",
];

fn split_words(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut prev_lower = false;
    for c in s.chars() {
        if c.is_alphanumeric() {
            if c.is_uppercase() && prev_lower && !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
            prev_lower = c.is_lowercase() || c.is_ascii_digit();
            cur.extend(c.to_lowercase());
        } else {
            prev_lower = false;
            if !cur.is_empty() {
                out.push(std::mem::take(&mut cur));
            }
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

pub fn keywords(task: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    split_words(task).into_iter().filter(|w| w.len() >= 3 && !STOP.contains(&w.as_str())).filter(|w| seen.insert(w.clone())).collect()
}

fn is_test(path: &str) -> bool {
    let p = path.to_lowercase();
    p.contains(".spec.")
        || p.contains(".test.")
        || p.contains("tests/")
        || p.rsplit('/').next().is_some_and(|name| name.starts_with("test_"))
        || p.contains("/test/")
        || p.ends_with("tests.cs")
        || p.ends_with("test.cs")
}

fn is_contract(path: &str) -> bool {
    let p = path.to_lowercase();
    p.contains("openapi")
        || p.contains("swagger")
        || p.ends_with(".http")
        || p.contains("dto")
        || p.contains("contract")
        || p.ends_with(".model.ts")
        || p.contains("/models/")
}

fn score_file(f: &FileEntry, kws: &[String], text: &str) -> (u32, Vec<String>) {
    let path = f.path.to_lowercase();
    let mut score = 0u32;
    let mut why: Vec<String> = Vec::new();
    for k in kws {
        if path.contains(k.as_str()) {
            score += 3;
            why.push(format!("path~{k}"));
        }
        let sym_hit = f.symbols.iter().any(|s| split_words(&s.name).iter().any(|w| w == k));
        if sym_hit {
            score += 2;
            why.push(format!("symbol~{k}"));
        }
        let hits = text.matches(k.as_str()).count().min(5) as u32;
        if hits > 0 {
            score += hits;
        }
    }
    (score, why)
}

/// `standards` should already be filtered to those active for the project.
pub fn task_context(root: &Path, map: &RepoMap, task: &str, limit: usize, standards: &[&Standard], exceptions: &Exceptions) -> TaskContext {
    let kws = keywords(task);
    let mut ctx = TaskContext { keywords: kws.clone(), ..Default::default() };
    ctx.constraints.extend(crate::map::unmapped_note(map));
    if kws.is_empty() {
        return ctx;
    }
    let lower_texts: BTreeMap<&str, String> = map
        .files
        .iter()
        .filter(|f| f.lines < 3000)
        .filter_map(|f| std::fs::read_to_string(root.join(&f.path)).ok().map(|t| (f.path.as_str(), t.to_lowercase())))
        .collect();

    let mut scored: Vec<(u32, &FileEntry, Vec<String>)> = map
        .files
        .iter()
        .filter_map(|f| {
            let text = lower_texts.get(f.path.as_str()).map(String::as_str).unwrap_or("");
            let (s, why) = score_file(f, &kws, text);
            (s > 0).then_some((s, f, why))
        })
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.path.cmp(&b.1.path)));

    let mut chosen: BTreeSet<&str> = BTreeSet::new();
    for (s, f, why) in &scored {
        if is_test(&f.path) || ctx.files.len() >= limit {
            continue;
        }
        chosen.insert(f.path.as_str());
        ctx.files.push(Picked {
            path: f.path.clone(),
            reason: if why.is_empty() { "content match".into() } else { why.join(", ") },
            score: *s,
        });
    }

    // Direct dependencies of the chosen files (what they need to compile / behave).
    let by_path: BTreeMap<&str, &FileEntry> = map.files.iter().map(|f| (f.path.as_str(), f)).collect();
    let mut dep_seen: BTreeSet<&str> = BTreeSet::new();
    for p in ctx.files.clone() {
        if let Some(f) = by_path.get(p.path.as_str()) {
            for d in &f.depends_on {
                if !chosen.contains(d.as_str()) && dep_seen.insert(d.as_str()) && ctx.dependencies.len() < limit / 2 + 1 {
                    ctx.dependencies.push(Picked { path: d.clone(), reason: format!("imported by {}", p.path), score: 0 });
                }
            }
        }
    }

    // Tests: matched by keywords, or depending on a chosen file, or named after it.
    let stems: Vec<String> =
        ctx.files.iter().filter_map(|p| p.path.rsplit('/').next()).map(|n| n.split('.').next().unwrap_or(n).to_lowercase()).collect();
    for f in &map.files {
        if !is_test(&f.path) || ctx.tests.len() >= limit {
            continue;
        }
        let depends = f.depends_on.iter().any(|d| chosen.contains(d.as_str()));
        let name = f.path.to_lowercase();
        let named = stems.iter().any(|s| s.len() > 2 && name.contains(s.as_str()));
        let kw_score = scored.iter().find(|(_, sf, _)| sf.path == f.path).map(|(s, _, _)| *s).unwrap_or(0);
        if depends || named || kw_score > 0 {
            let reason = if depends {
                "depends on a selected file"
            } else if named {
                "named after a selected file"
            } else {
                "keyword match"
            };
            ctx.tests.push(Picked { path: f.path.clone(), reason: reason.into(), score: kw_score });
        }
    }

    // Contracts and docs.
    for f in &map.files {
        if is_contract(&f.path)
            && (chosen.contains(f.path.as_str()) || dep_seen.contains(f.path.as_str()) || scored.iter().any(|(_, sf, _)| sf.path == f.path))
            && ctx.contracts.len() < limit
        {
            ctx.contracts.push(Picked { path: f.path.clone(), reason: "contract/DTO related to the task".into(), score: 0 });
        }
    }
    for rel in pes_core::fs::list_files(root) {
        let is_doc = rel == "README.md" || rel.starts_with("docs/adr/") || rel.starts_with("docs/specs/");
        if !is_doc || !rel.ends_with(".md") || rel.ends_with("template.md") {
            continue;
        }
        let text = std::fs::read_to_string(root.join(&rel)).unwrap_or_default().to_lowercase();
        let hits: usize = kws.iter().filter(|k| text.contains(k.as_str())).count();
        if hits > 0 && ctx.docs.len() < limit / 2 + 1 {
            ctx.docs.push(Picked { path: rel, reason: format!("mentions {hits} keyword(s)"), score: hits as u32 });
        }
    }
    ctx.docs.sort_by_key(|d| std::cmp::Reverse(d.score));

    // Standards whose name/summary/category mention the task.
    let mut stds: Vec<(usize, &Standard)> = standards
        .iter()
        .map(|s| {
            let hay = format!("{} {} {}", s.name, s.summary, s.category).to_lowercase();
            (kws.iter().filter(|k| hay.contains(k.as_str())).count(), *s)
        })
        .filter(|(n, _)| *n > 0)
        .collect();
    stds.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.id.cmp(&b.1.id)));
    ctx.standards = stds.into_iter().take(8).map(|(_, s)| format!("{} {}", s.id, s.name)).collect();

    // Constraints: exceptions touching the chosen files.
    for p in &ctx.files {
        for e in exceptions.items.iter().filter(|e| e.includes(&p.path)) {
            let c = format!("{}: exception for {} ({})", p.path, e.standard, e.reason);
            if !ctx.constraints.contains(&c) {
                ctx.constraints.push(c);
            }
        }
    }

    // Verification commands scoped to where the work will happen.
    if let Some(top) = ctx.files.first() {
        let dir = top.path.rsplit_once('/').map(|(d, _)| d).unwrap_or(".");
        ctx.suggested_commands.push(format!("pes validate --phase fast --scope {dir}"));
    }
    ctx.suggested_commands.push("pes validate".into());
    ctx
}

impl TaskContext {
    pub fn render(&self) -> String {
        let mut s = String::new();
        s.push_str(&format!("Keywords: {}\n", self.keywords.join(", ")));
        s.push_str("Candidates only: read them to confirm; absence here does not prove irrelevance.\n");
        let sect = |s: &mut String, title: &str, items: &[Picked]| {
            if !items.is_empty() {
                s.push_str(&format!("\n{title}\n"));
                for p in items {
                    s.push_str(&format!("  {}  ({})\n", p.path, p.reason));
                }
            }
        };
        sect(&mut s, "Files", &self.files);
        sect(&mut s, "Dependencies of those files", &self.dependencies);
        sect(&mut s, "Tests likely affected", &self.tests);
        sect(&mut s, "Contracts", &self.contracts);
        sect(&mut s, "Docs / decisions", &self.docs);
        if !self.standards.is_empty() {
            s.push_str("\nApplicable standards (pes standards show <ID>)\n");
            for st in &self.standards {
                s.push_str(&format!("  {st}\n"));
            }
        }
        if !self.constraints.is_empty() {
            s.push_str("\nConstraints\n");
            for c in &self.constraints {
                s.push_str(&format!("  {c}\n"));
            }
        }
        s.push_str("\nVerify with\n");
        for c in &self.suggested_commands {
            s.push_str(&format!("  {c}\n"));
        }
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::build_map;

    #[test]
    fn keywords_drop_stopwords_and_split_camel_case() {
        let k = keywords("Add rate limiting to the OrderController");
        assert!(k.contains(&"rate".to_string()) && k.contains(&"order".to_string()) && k.contains(&"controller".to_string()));
        assert!(!k.contains(&"the".to_string()) && !k.contains(&"add".to_string()));
    }

    #[test]
    fn finds_relevant_file_its_test_and_dependency() {
        let d = tempfile::tempdir().unwrap();
        let w = |rel: &str, t: &str| {
            let p = d.path().join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, t).unwrap();
        };
        w("src/price.ts", "export function price() {}\n");
        w("src/invoice.service.ts", "import { price } from './price';\nexport class InvoiceService {}\n");
        w("src/invoice.service.spec.ts", "import { InvoiceService } from './invoice.service';\n");
        w("src/unrelated.ts", "export class Other {}\n");
        let map = build_map(d.path(), None);
        let ctx = task_context(d.path(), &map, "change invoice totals", 5, &[], &Exceptions::default());
        assert_eq!(ctx.files[0].path, "src/invoice.service.ts");
        assert!(ctx.dependencies.iter().any(|p| p.path == "src/price.ts"));
        assert!(ctx.tests.iter().any(|p| p.path == "src/invoice.service.spec.ts"));
        assert!(!ctx.files.iter().any(|p| p.path == "src/unrelated.ts"));
    }
}
