//! Architecture views derived from the repository map: module dependency graph (with cycle
//! detection), Mermaid rendering, and a C4-style overview document.

use crate::map::RepoMap;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Serialize, Default)]
pub struct ModuleInfo {
    pub files: usize,
    pub lines: usize,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct ModuleGraph {
    pub modules: BTreeMap<String, ModuleInfo>,
    /// `(from, to)` with the number of file-level dependencies behind it.
    pub edges: Vec<(String, String, usize)>,
    /// Strongly connected components with more than one module (dependency cycles).
    pub cycles: Vec<Vec<String>>,
}

/// Module of a file: its directory truncated to `depth` segments (`.` for root files).
pub fn module_of(path: &str, depth: usize) -> String {
    let dir = path.rsplit_once('/').map(|(d, _)| d).unwrap_or(".");
    if dir == "." {
        return ".".into();
    }
    dir.split('/').take(depth.max(1)).collect::<Vec<_>>().join("/")
}

pub fn module_graph(map: &RepoMap, depth: usize) -> ModuleGraph {
    let mut g = ModuleGraph::default();
    let mut edge_counts: BTreeMap<(String, String), usize> = BTreeMap::new();
    for f in &map.files {
        let m = module_of(&f.path, depth);
        let info = g.modules.entry(m.clone()).or_default();
        info.files += 1;
        info.lines += f.lines;
        for dep in &f.depends_on {
            let to = module_of(dep, depth);
            if to != m {
                *edge_counts.entry((m.clone(), to)).or_default() += 1;
            }
        }
    }
    g.edges = edge_counts.into_iter().map(|((a, b), n)| (a, b, n)).collect();
    g.cycles = cycles(&g);
    g
}

/// Tarjan's strongly connected components; components of size > 1 are cycles.
fn cycles(g: &ModuleGraph) -> Vec<Vec<String>> {
    let names: Vec<&String> = g.modules.keys().collect();
    let index_of: BTreeMap<&String, usize> = names.iter().enumerate().map(|(i, n)| (*n, i)).collect();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); names.len()];
    for (a, b, _) in &g.edges {
        if let (Some(&i), Some(&j)) = (index_of.get(a), index_of.get(b)) {
            adj[i].push(j);
        }
    }
    struct State {
        index: usize,
        stack: Vec<usize>,
        on: Vec<bool>,
        idx: Vec<Option<usize>>,
        low: Vec<usize>,
        out: Vec<Vec<usize>>,
    }
    fn visit(v: usize, adj: &[Vec<usize>], s: &mut State) {
        s.idx[v] = Some(s.index);
        s.low[v] = s.index;
        s.index += 1;
        s.stack.push(v);
        s.on[v] = true;
        for &w in &adj[v] {
            match s.idx[w] {
                None => {
                    visit(w, adj, s);
                    s.low[v] = s.low[v].min(s.low[w]);
                }
                Some(wi) if s.on[w] => s.low[v] = s.low[v].min(wi),
                Some(_) => {}
            }
        }
        if Some(s.low[v]) == s.idx[v] {
            let mut comp = Vec::new();
            while let Some(w) = s.stack.pop() {
                s.on[w] = false;
                comp.push(w);
                if w == v {
                    break;
                }
            }
            if comp.len() > 1 {
                s.out.push(comp);
            }
        }
    }
    let n = names.len();
    let mut s = State { index: 0, stack: Vec::new(), on: vec![false; n], idx: vec![None; n], low: vec![0; n], out: Vec::new() };
    for v in 0..n {
        if s.idx[v].is_none() {
            visit(v, &adj, &mut s);
        }
    }
    let mut result: Vec<Vec<String>> = s
        .out
        .into_iter()
        .map(|c| {
            let mut v: Vec<String> = c.into_iter().map(|i| names[i].clone()).collect();
            v.sort();
            v
        })
        .collect();
    result.sort();
    result
}

fn node_id(m: &str) -> String {
    let id: String = m.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
    format!("m_{id}")
}

pub fn to_mermaid(g: &ModuleGraph) -> String {
    let in_cycle: BTreeSet<&String> = g.cycles.iter().flatten().collect();
    let mut s = String::from("flowchart LR\n");
    for (m, info) in &g.modules {
        s.push_str(&format!("  {}[\"{}<br/>{} files\"]\n", node_id(m), m, info.files));
    }
    for (a, b, n) in &g.edges {
        let style = if in_cycle.contains(a) && in_cycle.contains(b) { "==>" } else { "-->" };
        s.push_str(&format!("  {} {style}|{n}| {}\n", node_id(a), node_id(b)));
    }
    s
}

/// One deployable part of the system for the C4 container view.
pub struct Container<'a> {
    pub name: &'a str,
    pub technology: &'a str,
    /// `frontend`, `backend`, `infra`, ...
    pub kind: &'a str,
}

/// Markdown overview: container diagram (Mermaid C4), API contract table, module graph,
/// plus sections for the parts only a human can state (data flow, integrations).
pub fn overview_markdown(project: &str, containers: &[Container], map: &RepoMap, graph: &ModuleGraph) -> String {
    let mut s = format!("# Architecture overview: {project}\n\nGenerated by `pes arch c4`. Regenerate after structural changes; edit the human sections freely (they are preserved only if you move them out of the generated blocks).\n\n");
    s.push_str("## Containers (C4 level 2)\n\n```mermaid\nC4Container\n");
    s.push_str(&format!("  title Container diagram for {project}\n  Person(user, \"User\")\n  System_Boundary(sys, \"{project}\") {{\n"));
    for c in containers {
        s.push_str(&format!("    Container({}, \"{}\", \"{}\")\n", node_id(c.name), c.name, c.technology));
    }
    s.push_str("  }\n");
    let front = containers.iter().find(|c| c.kind == "frontend");
    let back = containers.iter().find(|c| c.kind == "backend");
    match (front, back) {
        (Some(f), Some(b)) => {
            s.push_str(&format!(
                "  Rel(user, {}, \"Uses\")\n  Rel({}, {}, \"Calls\", \"HTTPS/JSON\")\n",
                node_id(f.name),
                node_id(f.name),
                node_id(b.name)
            ));
        }
        (None, Some(b)) => s.push_str(&format!("  Rel(user, {}, \"Calls\", \"HTTPS\")\n", node_id(b.name))),
        (Some(f), None) => s.push_str(&format!("  Rel(user, {}, \"Uses\")\n", node_id(f.name))),
        (None, None) => {}
    }
    s.push_str("```\n\n## API contracts (from source)\n\n");
    let endpoints: Vec<_> = map.files.iter().flat_map(|f| f.endpoints.iter().map(move |e| (f, e))).collect();
    if endpoints.is_empty() {
        s.push_str("No HTTP endpoints found in the mapped source.\n\n");
    } else {
        s.push_str("| Method | Route | Defined at |\n|---|---|---|\n");
        for (f, e) in endpoints {
            s.push_str(&format!("| {} | `{}` | `{}:{}` |\n", e.method, e.route, f.path, e.line));
        }
        s.push('\n');
    }
    s.push_str("## Module boundaries and dependencies\n\n```mermaid\n");
    s.push_str(&to_mermaid(graph));
    s.push_str("```\n\n");
    if graph.cycles.is_empty() {
        s.push_str("No dependency cycles between modules.\n\n");
    } else {
        s.push_str("**Dependency cycles** (break these; see PES-ARCH-006):\n");
        for c in &graph.cycles {
            s.push_str(&format!("- {}\n", c.join(" <-> ")));
        }
        s.push('\n');
    }
    s.push_str("## Data flow\n\nDescribe how data moves for the main use cases (who writes, who reads, what is cached, what crosses a trust boundary).\n\n");
    s.push_str("## Integration map\n\nExternal systems, protocols, owners, failure behaviour (timeouts, retries, fallbacks), and the contract location for each.\n");
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::build_map;

    fn write(dir: &std::path::Path, rel: &str, text: &str) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    #[test]
    fn module_naming() {
        assert_eq!(module_of("src/a/b/c/File.cs", 2), "src/a");
        assert_eq!(module_of("File.cs", 2), ".");
    }

    #[test]
    fn detects_cycles_between_modules() {
        let d = tempfile::tempdir().unwrap();
        write(d.path(), "a/x.ts", "import { y } from '../b/y';\nexport const x = 1;\n");
        write(d.path(), "b/y.ts", "import { x } from '../a/x';\nexport const y = 1;\n");
        write(d.path(), "c/z.ts", "import { x } from '../a/x';\nexport const z = 1;\n");
        let g = module_graph(&build_map(d.path(), None), 1);
        assert_eq!(g.cycles, vec![vec!["a".to_string(), "b".to_string()]]);
        assert!(g.edges.iter().any(|(a, b, _)| a == "c" && b == "a"));
        assert!(to_mermaid(&g).contains("==>"), "cycle edges are highlighted");
    }

    #[test]
    fn acyclic_graph_has_no_cycles() {
        let d = tempfile::tempdir().unwrap();
        write(d.path(), "a/x.ts", "export const x = 1;\n");
        write(d.path(), "b/y.ts", "import { x } from '../a/x';\n");
        assert!(module_graph(&build_map(d.path(), None), 1).cycles.is_empty());
    }
}
