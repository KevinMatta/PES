//! Structural repository map. Symbols come from tree-sitter parse trees; endpoints and
//! Angular selectors from narrow regexes. Files are ranked by how many other files depend on them.

use pes_core::fs::list_files;
use regex::Regex;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use tree_sitter::{Node, Parser};

#[derive(Debug, Clone, Serialize)]
pub struct Symbol {
    pub kind: String,
    pub name: String,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct Endpoint {
    pub method: String,
    pub route: String,
    pub line: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileEntry {
    pub path: String,
    pub lang: &'static str,
    pub lines: usize,
    pub symbols: Vec<Symbol>,
    /// Raw import targets (`using` namespaces for C#, module specifiers for TypeScript).
    pub imports: Vec<String>,
    pub endpoints: Vec<Endpoint>,
    /// Angular component selectors declared in this file.
    pub components: Vec<String>,
    /// Namespaces declared (C#).
    pub namespaces: Vec<String>,
    /// Files that depend on this one (filled after all files are parsed).
    pub inbound: usize,
    /// Resolved paths of files this file depends on.
    pub depends_on: Vec<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct RepoMap {
    pub files: Vec<FileEntry>,
}

fn lang_of(path: &str) -> Option<&'static str> {
    let ext = path.rsplit('.').next()?;
    match ext {
        "cs" => Some("csharp"),
        "ts" => Some("typescript"),
        "tsx" => Some("tsx"),
        "rs" => Some("rust"),
        _ => None,
    }
}

fn language(lang: &str) -> tree_sitter::Language {
    match lang {
        "csharp" => tree_sitter_c_sharp::LANGUAGE.into(),
        "typescript" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        _ => tree_sitter_rust::LANGUAGE.into(),
    }
}

/// Node kinds worth listing, with the label shown in the map.
fn symbol_kind(lang: &str, kind: &str) -> Option<&'static str> {
    match (lang, kind) {
        ("csharp", "class_declaration") => Some("class"),
        ("csharp", "interface_declaration") => Some("interface"),
        ("csharp", "record_declaration") => Some("record"),
        ("csharp", "struct_declaration") => Some("struct"),
        ("csharp", "enum_declaration") => Some("enum"),
        ("csharp", "method_declaration") => Some("method"),
        ("typescript" | "tsx", "class_declaration" | "abstract_class_declaration") => Some("class"),
        ("typescript" | "tsx", "interface_declaration") => Some("interface"),
        ("typescript" | "tsx", "function_declaration") => Some("function"),
        ("typescript" | "tsx", "method_definition") => Some("method"),
        ("typescript" | "tsx", "type_alias_declaration") => Some("type"),
        ("typescript" | "tsx", "enum_declaration") => Some("enum"),
        ("rust", "struct_item") => Some("struct"),
        ("rust", "enum_item") => Some("enum"),
        ("rust", "trait_item") => Some("trait"),
        ("rust", "function_item") => Some("fn"),
        _ => None,
    }
}

fn collect(node: Node, src: &[u8], lang: &str, entry: &mut FileEntry) {
    let kind = node.kind();
    if let Some(label) = symbol_kind(lang, kind) {
        if let Some(name) = node.child_by_field_name("name").and_then(|n| n.utf8_text(src).ok()) {
            entry.symbols.push(Symbol { kind: label.into(), name: name.to_string(), line: node.start_position().row + 1 });
        }
    }
    match (lang, kind) {
        ("csharp", "namespace_declaration" | "file_scoped_namespace_declaration") => {
            if let Some(n) = node.child_by_field_name("name").and_then(|n| n.utf8_text(src).ok()) {
                entry.namespaces.push(n.to_string());
            }
        }
        ("csharp", "using_directive") => {
            let text = node.utf8_text(src).unwrap_or_default();
            let t = text.trim().trim_start_matches("global ").trim_start_matches("using").trim().trim_end_matches(';').trim();
            if !t.starts_with("static ") && !t.contains('=') && !t.is_empty() {
                entry.imports.push(t.to_string());
            }
        }
        ("typescript" | "tsx", "import_statement") => {
            if let Some(s) = node.child_by_field_name("source").and_then(|n| n.utf8_text(src).ok()) {
                entry.imports.push(s.trim_matches(['\'', '"']).to_string());
            }
        }
        _ => {}
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        collect(child, src, lang, entry);
    }
}

/// Minimal-API endpoints, attribute endpoints, Angular selectors. The patterns are literals
/// verified by the unit tests below, so compilation cannot fail at runtime.
#[allow(clippy::expect_used)]
fn endpoint_regexes() -> (Regex, Regex, Regex) {
    (
        Regex::new(r#"\.Map(Get|Post|Put|Delete|Patch)\s*\(\s*"([^"]*)""#).expect("static regex"),
        Regex::new(r#"\[Http(Get|Post|Put|Delete|Patch)(?:\(\s*"([^"]*)"\s*\))?\]"#).expect("static regex"),
        Regex::new(r#"selector:\s*['"]([^'"]+)['"]"#).expect("static regex"),
    )
}

fn parse_file(root: &Path, rel: &str, lang: &'static str, rx: &(Regex, Regex, Regex)) -> Option<FileEntry> {
    let text = std::fs::read_to_string(root.join(rel)).ok()?;
    if text.len() > 600_000 {
        return None;
    }
    let mut entry = FileEntry {
        path: rel.to_string(),
        lang,
        lines: text.lines().count(),
        symbols: Vec::new(),
        imports: Vec::new(),
        endpoints: Vec::new(),
        components: Vec::new(),
        namespaces: Vec::new(),
        inbound: 0,
        depends_on: Vec::new(),
    };
    let mut parser = Parser::new();
    if parser.set_language(&language(lang)).is_ok() {
        if let Some(tree) = parser.parse(&text, None) {
            collect(tree.root_node(), text.as_bytes(), lang, &mut entry);
        }
    }
    for (i, line) in text.lines().enumerate() {
        for re in [&rx.0, &rx.1] {
            if let Some(c) = re.captures(line) {
                entry.endpoints.push(Endpoint {
                    method: c.get(1).map(|m| m.as_str().to_uppercase()).unwrap_or_default(),
                    route: c.get(2).map(|m| m.as_str().to_string()).unwrap_or_default(),
                    line: i + 1,
                });
            }
        }
    }
    if lang == "typescript" && text.contains("@Component") {
        for c in rx.2.captures_iter(&text) {
            if let Some(m) = c.get(1) {
                entry.components.push(m.as_str().to_string());
            }
        }
    }
    Some(entry)
}

/// Resolve a relative TypeScript import against the known file set.
fn resolve_ts(from: &str, spec: &str, known: &BTreeSet<String>) -> Option<String> {
    if !spec.starts_with('.') {
        return None;
    }
    let mut parts: Vec<&str> = from.split('/').collect();
    parts.pop();
    for seg in spec.split('/') {
        match seg {
            "." | "" => {}
            ".." => {
                parts.pop();
            }
            s => parts.push(s),
        }
    }
    let base = parts.join("/");
    [format!("{base}.ts"), format!("{base}/index.ts"), format!("{base}.tsx"), base.clone()].into_iter().find(|c| known.contains(c))
}

/// Build the map for `root`, optionally restricted to a sub-path.
pub fn build_map(root: &Path, scope: Option<&str>) -> RepoMap {
    let all = list_files(root);
    let rx = endpoint_regexes();
    let mut files: Vec<FileEntry> = all
        .iter()
        .filter(|p| match scope {
            None => true,
            Some(s) => {
                let s = s.replace('\\', "/");
                let s = s.trim_end_matches('/');
                p.as_str() == s || p.starts_with(&format!("{s}/"))
            }
        })
        .filter_map(|p| lang_of(p).and_then(|l| parse_file(root, p, l, &rx)))
        .collect();

    let known: BTreeSet<String> = files.iter().map(|f| f.path.clone()).collect();
    let mut ns_files: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for f in &files {
        for ns in &f.namespaces {
            ns_files.entry(ns.clone()).or_default().push(f.path.clone());
        }
    }
    let mut inbound: BTreeMap<String, usize> = BTreeMap::new();
    for f in &mut files {
        let mut deps: BTreeSet<String> = BTreeSet::new();
        for imp in &f.imports {
            if f.lang == "csharp" {
                if let Some(targets) = ns_files.get(imp) {
                    deps.extend(targets.iter().filter(|t| **t != f.path).cloned());
                }
            } else if let Some(t) = resolve_ts(&f.path, imp, &known) {
                deps.insert(t);
            }
        }
        for d in &deps {
            *inbound.entry(d.clone()).or_default() += 1;
        }
        f.depends_on = deps.into_iter().collect();
    }
    for f in &mut files {
        f.inbound = inbound.get(&f.path).copied().unwrap_or(0);
    }
    files.sort_by(|a, b| b.inbound.cmp(&a.inbound).then(a.path.cmp(&b.path)));
    RepoMap { files }
}

/// Compact text rendering within a line budget. Most-depended-on files come first.
pub fn render_map(map: &RepoMap, max_lines: usize) -> String {
    let mut out = String::new();
    let mut used = 0usize;
    let endpoints: Vec<(&FileEntry, &Endpoint)> = map.files.iter().flat_map(|f| f.endpoints.iter().map(move |e| (f, e))).collect();
    if !endpoints.is_empty() {
        out.push_str("Endpoints:\n");
        used += 1;
        for (f, e) in endpoints.iter().take(40) {
            out.push_str(&format!("  {:<6} {}  ({}:{})\n", e.method, e.route, f.path, e.line));
            used += 1;
        }
    }
    let comps: Vec<(&str, &FileEntry)> = map.files.iter().flat_map(|f| f.components.iter().map(move |c| (c.as_str(), f))).collect();
    if !comps.is_empty() {
        out.push_str("Components:\n");
        used += 1;
        for (sel, f) in comps.iter().take(40) {
            out.push_str(&format!("  <{sel}>  ({})\n", f.path));
            used += 1;
        }
    }
    out.push_str("Files (most depended-on first):\n");
    used += 1;
    let mut shown = 0usize;
    for f in &map.files {
        if used >= max_lines {
            break;
        }
        let syms: Vec<String> = f
            .symbols
            .iter()
            .filter(|s| s.kind != "method" && s.kind != "function" || f.symbols.len() <= 6)
            .take(10)
            .map(|s| format!("{} {}", s.kind, s.name))
            .collect();
        out.push_str(&format!("  {} [{} lines, used by {}] {}\n", f.path, f.lines, f.inbound, syms.join(", ")));
        used += 1;
        shown += 1;
    }
    if shown < map.files.len() {
        out.push_str(&format!("  ... {} more files omitted (use --scope <dir> or raise --max-lines)\n", map.files.len() - shown));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(dir: &Path, rel: &str, text: &str) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }

    #[test]
    fn maps_csharp_symbols_endpoints_and_dependencies() {
        let d = tempfile::tempdir().unwrap();
        write(d.path(), "Domain/Item.cs", "namespace Shop.Domain;\npublic class Item { public void Rename(string n) {} }\n");
        write(
            d.path(),
            "Api/Program.cs",
            "using Shop.Domain;\nvar app = Builder.Build();\napp.MapGet(\"/api/items\", () => 1);\npublic class Handler {}\n",
        );
        let m = build_map(d.path(), None);
        let item = m.files.iter().find(|f| f.path == "Domain/Item.cs").unwrap();
        assert_eq!(item.inbound, 1, "Program.cs depends on the Shop.Domain namespace");
        assert!(item.symbols.iter().any(|s| s.name == "Item" && s.kind == "class"));
        let prog = m.files.iter().find(|f| f.path == "Api/Program.cs").unwrap();
        assert_eq!(prog.endpoints[0].route, "/api/items");
        assert_eq!(prog.endpoints[0].method, "GET");
    }

    #[test]
    fn maps_typescript_imports_and_components() {
        let d = tempfile::tempdir().unwrap();
        write(d.path(), "src/a.ts", "export class A {}\n");
        write(
            d.path(),
            "src/b.component.ts",
            "import { A } from './a';\n@Component({ selector: 'app-b', template: '' })\nexport class B { go() {} }\n",
        );
        let m = build_map(d.path(), None);
        let a = m.files.iter().find(|f| f.path == "src/a.ts").unwrap();
        assert_eq!(a.inbound, 1);
        let b = m.files.iter().find(|f| f.path == "src/b.component.ts").unwrap();
        assert_eq!(b.components, vec!["app-b".to_string()]);
    }

    #[test]
    fn scope_restricts_files() {
        let d = tempfile::tempdir().unwrap();
        write(d.path(), "x/a.ts", "export class A {}\n");
        write(d.path(), "y/b.ts", "export class B {}\n");
        assert_eq!(build_map(d.path(), Some("x")).files.len(), 1);
    }
}
