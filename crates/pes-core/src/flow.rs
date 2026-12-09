//! Flow files: one user journey per file under `flows/`. The same files are executed against the
//! running app (`pes flow run`) and rendered into `FEATURES.md` (`pes flow map`), so the map of
//! what users can do cannot drift from what is checked.

use std::path::Path;

pub const FLOWS_DIR: &str = "flows";
pub const MAP_FILE: &str = "FEATURES.md";
pub const BASE_URL_FILE: &str = "base.url";
const METHODS: &[&str] = &["GET", "POST", "PUT", "PATCH", "DELETE"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    Open(String),
    Fill { field: String, text: String, enter: bool },
    Click(String),
    Expect(String),
    Absent(String),
    Checked(String),
    Header { name: String, value: String },
    Request { method: String, path: String, body: Option<String> },
    Status(u16),
    Save { variable: String, field: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Flow {
    /// File name without extension.
    pub name: String,
    pub user: String,
    /// Folder or file that implements the journey, relative to the project.
    pub code: String,
    pub route: Option<String>,
    /// Each step with its line number and source text, for error messages.
    pub steps: Vec<(usize, String, Step)>,
}

impl Flow {
    /// HTTP flows talk to an API directly; the others drive a browser.
    pub fn is_http(&self) -> bool {
        self.steps.iter().any(|(_, _, step)| matches!(step, Step::Request { .. }))
    }

    pub fn parse(name: &str, text: &str) -> Result<Self, String> {
        let (mut user, mut code, mut route, mut steps) = (None, None, None, Vec::new());
        for (index, raw) in text.lines().enumerate() {
            let line = raw.trim();
            let number = index + 1;
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if let Some(value) = line.strip_prefix("user:") {
                user = Some(value.trim().to_string());
            } else if let Some(value) = line.strip_prefix("code:") {
                code = Some(value.trim().trim_end_matches('/').replace('\\', "/"));
            } else if let Some(value) = line.strip_prefix("route:") {
                route = Some(value.trim().to_string());
            } else {
                let step = parse_step(line).map_err(|e| format!("{name}.flow:{number}: {e}"))?;
                steps.push((number, line.to_string(), step));
            }
        }
        let required =
            |value: Option<String>, key: &str| value.filter(|v| !v.is_empty()).ok_or_else(|| format!("{name}.flow: missing `{key}:` line"));
        let flow = Self { name: name.to_string(), user: required(user, "user")?, code: required(code, "code")?, route, steps };
        flow.validate().map_err(|e| format!("{name}.flow: {e}"))?;
        Ok(flow)
    }

    fn validate(&self) -> Result<(), &'static str> {
        let has = |wanted: fn(&Step) -> bool| self.steps.iter().any(|(_, _, step)| wanted(step));
        if !has(|s| matches!(s, Step::Expect(_) | Step::Absent(_) | Step::Checked(_) | Step::Status(_))) {
            return Err("a flow must check something: add `expect`, `absent`, `checked` or `expect-status`");
        }
        let browser = has(|s| matches!(s, Step::Open(_) | Step::Fill { .. } | Step::Click(_) | Step::Checked(_)));
        if self.is_http() {
            return if browser { Err("do not mix HTTP requests with browser steps") } else { Ok(()) };
        }
        if has(|s| matches!(s, Step::Status(_) | Step::Header { .. } | Step::Save { .. })) {
            return Err("`header`, `save` and `expect-status` need an HTTP request such as `GET /path`");
        }
        if self.route.is_none() && !matches!(self.steps.first(), Some((_, _, Step::Open(_)))) {
            return Err("a browser flow needs a `route:` line or starts with `open <path>`");
        }
        Ok(())
    }
}

fn parse_step(line: &str) -> Result<Step, String> {
    let (command, rest) = line.split_once(char::is_whitespace).map_or((line, ""), |(c, r)| (c, r.trim()));
    if METHODS.contains(&command) {
        let (path, body) = rest.split_once(char::is_whitespace).map_or((rest, None), |(p, b)| (p, Some(b.trim().to_string())));
        if !["/", "http://", "https://"].iter().any(|start| path.starts_with(start)) {
            return Err(format!("`{command}` needs a path that starts with `/` or a full http(s) URL"));
        }
        return Ok(Step::Request { method: command.to_string(), path: path.to_string(), body });
    }
    if command == "header" {
        let (name, value) = rest.split_once(':').ok_or("`header` is written `header Name: value`")?;
        return Ok(Step::Header { name: name.trim().to_string(), value: value.trim().to_string() });
    }
    parse_words(command, &words(rest)?)
}

fn parse_words(command: &str, args: &[String]) -> Result<Step, String> {
    let one = || match args {
        [value] if !value.is_empty() => Ok(value.clone()),
        _ => Err(format!("`{command}` takes one value; quote it if it has spaces")),
    };
    match command {
        "open" => Ok(Step::Open(one()?)),
        "click" => Ok(Step::Click(one()?)),
        "expect" => Ok(Step::Expect(one()?)),
        "absent" => Ok(Step::Absent(one()?)),
        "checked" => Ok(Step::Checked(one()?)),
        "expect-status" => {
            let value = one()?;
            let code = value.parse().ok().filter(|c| (100..600).contains(c));
            code.map(Step::Status).ok_or_else(|| format!("`{value}` is not an HTTP status"))
        }
        // An empty text is allowed: clearing a field is a case worth checking.
        "fill" => match args {
            [field, text] => Ok(Step::Fill { field: field.clone(), text: text.clone(), enter: false }),
            [field, text, key] if key == "enter" => Ok(Step::Fill { field: field.clone(), text: text.clone(), enter: true }),
            _ => Err("`fill` is written `fill <field> <text> [enter]`".to_string()),
        },
        "save" => match args {
            [variable, field] => Ok(Step::Save { variable: variable.clone(), field: field.clone() }),
            _ => Err("`save` is written `save <variable> <json field>`".to_string()),
        },
        _ => Err(format!("unknown step `{command}`")),
    }
}

/// Split on spaces, keeping `"quoted text"` together.
fn words(text: &str) -> Result<Vec<String>, String> {
    let mut words = Vec::new();
    let mut rest = text.trim_start();
    while !rest.is_empty() {
        let (word, tail) = if let Some(quoted) = rest.strip_prefix('"') {
            quoted.split_once('"').ok_or("missing closing quote")?
        } else {
            rest.split_once(char::is_whitespace).unwrap_or((rest, ""))
        };
        words.push(word.to_string());
        rest = tail.trim_start();
    }
    Ok(words)
}

/// Every `flows/*.flow` of a project, sorted by name. No folder means no flows.
pub fn load(project: &Path) -> Result<Vec<Flow>, String> {
    let dir = project.join(FLOWS_DIR);
    let Ok(entries) = std::fs::read_dir(&dir) else {
        return Ok(Vec::new());
    };
    let mut flows = Vec::new();
    for entry in entries {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_none_or(|e| e != "flow") {
            continue;
        }
        let name = path.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        flows.push(Flow::parse(&name, &text)?);
    }
    flows.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(flows)
}

fn cell(text: &str) -> String {
    text.replace('|', "\\|")
}

fn entry_point(flow: &Flow) -> String {
    if let Some(route) = &flow.route {
        return format!("`{}`", cell(route));
    }
    let mut seen: Vec<String> = Vec::new();
    // Requests made before the last `header` only prepare the caller (asking for a token).
    let setup = flow.steps.iter().rposition(|(_, _, step)| matches!(step, Step::Header { .. })).map_or(0, |last| last + 1);
    for (_, _, step) in &flow.steps[setup..] {
        let text = match step {
            Step::Request { method, path, .. } => format!("`{method} {}`", cell(path)),
            Step::Open(path) => format!("`{}`", cell(path)),
            _ => continue,
        };
        if !seen.contains(&text) {
            seen.push(text);
        }
    }
    seen.join(", ")
}

/// The content of `FEATURES.md` for these flows.
pub fn render_map(flows: &[Flow]) -> String {
    let mut map = String::from(
        "# Feature map\n\n\
         What a user can do, where it lives and the flow that proves it. Read this before searching the code.\n\
         Generated by `pes flow map`: edit the files in `flows/`, not this one.\n\n\
         | User can | Entry point | Code | Flow |\n|---|---|---|---|\n",
    );
    for flow in flows {
        map.push_str(&format!(
            "| {} | {} | `{}` | `{FLOWS_DIR}/{}.flow` |\n",
            cell(&flow.user),
            entry_point(flow),
            cell(&flow.code),
            flow.name
        ));
    }
    map
}

/// Whether some flow points at `file` or at a folder that contains it.
pub fn covers(flows: &[Flow], file: &str) -> bool {
    flows.iter().any(|flow| file == flow.code || file.strip_prefix(&flow.code).is_some_and(|rest| rest.starts_with('/')))
}

#[cfg(test)]
mod tests {
    use super::*;

    const UI: &str =
        "user: Add a task\ncode: src/features/tasks/\nroute: /tasks\n\nfill Title \"Buy milk\"\nclick \"Add task\"\nexpect \"Buy milk\"\n";

    #[test]
    fn parses_quoted_values_and_trims_the_code_folder() {
        let flow = Flow::parse("add", UI).unwrap();
        assert_eq!(flow.code, "src/features/tasks");
        assert_eq!(flow.steps[1].2, Step::Click("Add task".into()));
        assert!(!flow.is_http());
    }

    #[test]
    fn parses_an_http_flow_with_a_json_body_that_has_spaces() {
        let text = "user: Create\ncode: src/Api\nheader Authorization: Bearer ${T}\nPOST /items {\"name\": \"a b\"}\nexpect-status 201\nsave id id\n";
        let flow = Flow::parse("create", text).unwrap();
        assert!(flow.is_http());
        assert_eq!(
            flow.steps[1].2,
            Step::Request { method: "POST".into(), path: "/items".into(), body: Some("{\"name\": \"a b\"}".into()) }
        );
    }

    #[test]
    fn an_empty_text_clears_a_field() {
        let text = "user: u\ncode: c\nroute: /\nfill Title \"\" enter\nexpect required\n";
        assert_eq!(Flow::parse("f", text).unwrap().steps[0].2, Step::Fill { field: "Title".into(), text: String::new(), enter: true });
    }

    #[test]
    fn rejects_malformed_flows_with_the_reason() {
        let cases = [
            ("code: c\nroute: /\nexpect x", "missing `user:`"),
            ("user: u\nroute: /\nexpect x", "missing `code:`"),
            ("user: u\ncode: c\nroute: /\nclick Save", "must check something"),
            ("user: u\ncode: c\nroute: /\nexpect \"open", "missing closing quote"),
            ("user: u\ncode: c\nroute: /\nexpect two words", "takes one value"),
            ("user: u\ncode: c\nroute: /\nhover x\nexpect x", "unknown step `hover`"),
            ("user: u\ncode: c\nexpect x", "needs a `route:`"),
            ("user: u\ncode: c\nGET /a\nclick x\nexpect-status 200", "do not mix"),
            ("user: u\ncode: c\nroute: /\nexpect-status 200", "need an HTTP request"),
            ("user: u\ncode: c\nGET items\nexpect-status 200", "starts with `/`"),
            ("user: u\ncode: c\nGET /a\nexpect-status 99", "not an HTTP status"),
        ];
        for (text, reason) in cases {
            let error = Flow::parse("f", text).unwrap_err();
            assert!(error.contains(reason), "{text:?} gave {error:?}");
        }
    }

    #[test]
    fn covers_files_inside_the_folder_but_not_siblings_with_the_same_prefix() {
        let flows = [Flow::parse("add", UI).unwrap()];
        assert!(covers(&flows, "src/features/tasks/TasksPage.tsx"));
        assert!(!covers(&flows, "src/features/tasks-archive/Page.tsx"));
        assert!(!covers(&[], "src/features/tasks/TasksPage.tsx"));
    }

    #[test]
    fn map_lists_each_flow_and_escapes_table_separators() {
        let flow = Flow::parse("f", "user: a | b\ncode: c\nGET /x\nGET /x\nexpect-status 200\n").unwrap();
        let map = render_map(&[flow]);
        assert!(map.contains("| a \\| b | `GET /x` | `c` | `flows/f.flow` |"), "{map}");
    }

    #[test]
    fn a_project_without_a_flows_folder_has_no_flows() {
        assert!(load(Path::new("does-not-exist")).unwrap().is_empty());
    }

    #[test]
    fn the_token_request_is_not_listed_as_an_entry_point() {
        let text = "user: u
code: c
POST /dev/token
save t access_token
header Authorization: Bearer ${t}
GET /items
expect-status 200";
        let map = render_map(&[Flow::parse("f", text).unwrap()]);
        assert!(map.contains("`GET /items`") && !map.contains("/dev/token"), "{map}");
    }
}
