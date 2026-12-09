#![allow(clippy::unwrap_used, clippy::expect_used)]
//! End-to-end CLI tests. Engine behaviour is tested against a small fixture content set
//! (the real `core` plugin, instructions and standards plus a `mini` stack) so results do not
//! depend on the .NET/Angular toolchains. `real_content_*` tests use the repository content.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap() {
        let e = e.unwrap();
        let to = dst.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &to);
        } else {
            std::fs::copy(e.path(), to).unwrap();
        }
    }
}

/// A PES_HOME with the real core content plus the `mini` fixture stack.
fn make_home() -> tempfile::TempDir {
    let home = tempfile::tempdir().unwrap();
    let root = repo_root();
    copy_dir(&root.join("standards"), &home.path().join("standards"));
    copy_dir(&root.join("instructions"), &home.path().join("instructions"));
    copy_dir(&root.join("plugins/core"), &home.path().join("plugins/core"));
    let fx = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/mini");
    copy_dir(&fx, home.path());
    home
}

struct Run {
    out: Output,
}

impl Run {
    fn code(&self) -> i32 {
        self.out.status.code().unwrap_or(-1)
    }
    fn stdout(&self) -> String {
        String::from_utf8_lossy(&self.out.stdout).to_string()
    }
    fn stderr(&self) -> String {
        String::from_utf8_lossy(&self.out.stderr).to_string()
    }
}

fn pes(home: &Path, args: &[&str]) -> Run {
    let out = Command::new(env!("CARGO_BIN_EXE_pes")).args(args).env("PES_HOME", home).output().unwrap();
    Run { out }
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

/// Generate the `mini-app` project into `<tmp>/demo` and return (home, workspace, project dir).
fn project() -> (tempfile::TempDir, tempfile::TempDir, PathBuf) {
    let home = make_home();
    let ws = tempfile::tempdir().unwrap();
    let dir = ws.path().join("demo");
    let r = pes(
        home.path(),
        &["create", "--stack", "mini-app", "--name", "Demo", "--dir", s(&dir), "--yes", "--no-setup", "--agents", "claude,cursor"],
    );
    assert_eq!(r.code(), 0, "create failed: {}{}", r.stdout(), r.stderr());
    (home, ws, dir)
}

#[test]
fn create_generates_expected_files_and_validates_clean() {
    let (home, _ws, dir) = project();
    for f in [
        "AGENTS.md",
        "CLAUDE.md",
        ".cursor/rules/pes.mdc",
        ".pes/pes.toml",
        ".pes/standards.lock.toml",
        ".pes/exceptions.toml",
        "docs/adr/0001-record-architecture-decisions.md",
        ".github/workflows/ci.yml",
        "README.md",
    ] {
        assert!(dir.join(f).exists(), "missing {f}");
    }
    let agents = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
    assert!(agents.lines().count() <= 150, "AGENTS.md must stay compact");
    assert!(agents.contains("Execution protocol"));
    let v = pes(home.path(), &["validate", "--path", s(&dir)]);
    assert_eq!(v.code(), 0, "{}", v.stdout());
    assert!(v.stdout().contains("Result: OK"));
}

#[test]
fn validate_reports_violation_with_location_and_fix() {
    let (home, _ws, dir) = project();
    std::fs::write(dir.join("src/notes.txt"), "hello\nFIXME later\n").unwrap();
    let v = pes(home.path(), &["validate", "--path", s(&dir)]);
    assert_eq!(v.code(), 1);
    let out = v.stdout();
    assert!(out.contains("PES-MINI-001"), "{out}");
    assert!(out.contains("src/notes.txt:2"), "{out}");
    assert!(out.contains("fix:"), "{out}");
    assert!(out.contains("Standards failed (1)"), "{out}");
}

#[test]
fn exception_turns_failure_into_exempt() {
    let (home, _ws, dir) = project();
    std::fs::write(dir.join("src/notes.txt"), "FIXME\n").unwrap();
    std::fs::write(
        dir.join(".pes/exceptions.toml"),
        "[[exception]]\nstandard = \"PES-MINI-001\"\npaths = [\"src/**\"]\nreason = \"legacy notes\"\ndate = \"2026-01-01\"\n",
    )
    .unwrap();
    let v = pes(home.path(), &["validate", "--path", s(&dir), "--all"]);
    assert_eq!(v.code(), 0, "{}", v.stdout());
    assert!(v.stdout().contains("EXEMPT PES-MINI-001"));
}

#[test]
fn scope_limits_what_is_checked() {
    let (home, _ws, dir) = project();
    std::fs::write(dir.join("src/notes.txt"), "FIXME\n").unwrap();
    let v = pes(home.path(), &["validate", "--path", s(&dir), "--scope", "docs"]);
    assert_eq!(v.code(), 0, "{}", v.stdout());
}

#[test]
fn secrets_are_detected_without_external_tools() {
    let (home, _ws, dir) = project();
    std::fs::write(dir.join("src/config.txt"), "password = \"hunter2hunter2hunter2\"\n").unwrap();
    let v = pes(home.path(), &["validate", "--path", s(&dir)]);
    assert_eq!(v.code(), 1);
    assert!(v.stdout().contains("PES-SEC-001"));
    assert!(v.stdout().contains("src/config.txt:1"));
}

#[test]
fn sync_check_detects_drift_and_sync_repairs_it() {
    let (home, _ws, dir) = project();
    assert_eq!(pes(home.path(), &["sync", "--path", s(&dir), "--check"]).code(), 0);
    let current = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
    std::fs::write(
        dir.join("AGENTS.md"),
        format!(
            "{current}
hand edited line
"
        ),
    )
    .unwrap();
    let drift = pes(home.path(), &["sync", "--path", s(&dir), "--check"]);
    assert_eq!(drift.code(), 1);
    // validate also catches it (PES-GOV-003).
    let v = pes(home.path(), &["validate", "--path", s(&dir)]);
    assert_eq!(v.code(), 1);
    assert!(v.stdout().contains("PES-GOV-003"));
    assert_eq!(pes(home.path(), &["sync", "--path", s(&dir)]).code(), 0);
    assert_eq!(pes(home.path(), &["validate", "--path", s(&dir)]).code(), 0);
}

#[test]
fn project_notes_flow_into_generated_instructions() {
    let (home, _ws, dir) = project();
    std::fs::write(dir.join(".pes/instructions/project.md"), "Domain term: Widget means a billable unit.\n").unwrap();
    assert_eq!(pes(home.path(), &["sync", "--path", s(&dir)]).code(), 0);
    assert!(std::fs::read_to_string(dir.join("AGENTS.md")).unwrap().contains("Widget means a billable unit"));
    assert!(std::fs::read_to_string(dir.join(".cursor/rules/pes.mdc")).unwrap().contains("Widget"));
}

#[test]
fn create_refuses_to_overwrite_and_unknown_stack_lists_options() {
    let (home, ws, dir) = project();
    let again = pes(home.path(), &["create", "--stack", "mini-app", "--name", "Demo", "--dir", s(&dir), "--yes", "--no-setup"]);
    assert_eq!(again.code(), 2);
    assert!(again.stderr().contains("already exists"), "{}", again.stderr());
    let other = ws.path().join("other");
    let bad = pes(home.path(), &["create", "--stack", "nope", "--name", "X", "--dir", s(&other), "--yes"]);
    assert_eq!(bad.code(), 2);
    assert!(bad.stderr().contains("mini-app"), "{}", bad.stderr());
    let dry = pes(home.path(), &["create", "--stack", "mini-app", "--name", "X", "--dir", s(&other), "--yes", "--dry-run"]);
    assert_eq!(dry.code(), 0);
    assert!(!other.exists(), "dry run must not write");
}

#[test]
fn spec_adr_and_learn_create_numbered_documents() {
    let (home, _ws, dir) = project();
    assert_eq!(pes(home.path(), &["spec", "feature", "Rate limit login", "--path", s(&dir)]).code(), 0);
    assert!(dir.join("docs/specs/001-feature-rate-limit-login.md").exists());
    assert_eq!(pes(home.path(), &["spec", "bug", "Crash on empty cart", "--path", s(&dir)]).code(), 0);
    assert!(dir.join("docs/specs/002-bug-crash-on-empty-cart.md").exists());
    assert_eq!(pes(home.path(), &["spec", "nonsense", "x", "--path", s(&dir)]).code(), 2);

    assert_eq!(pes(home.path(), &["adr", "Use PostgreSQL", "--path", s(&dir)]).code(), 0);
    let adr = std::fs::read_to_string(dir.join("docs/adr/0002-use-postgresql.md")).unwrap();
    assert!(adr.starts_with("# 2. Use PostgreSQL"), "{adr}");

    let l = pes(home.path(), &["learn", "agent used console logging instead of the logger", "--path", s(&dir)]);
    assert_eq!(l.code(), 0, "{}{}", l.stdout(), l.stderr());
    let learned = std::fs::read_dir(dir.join(".pes/learning")).unwrap().next().unwrap().unwrap().path();
    let text = std::fs::read_to_string(learned).unwrap();
    assert!(text.contains("Prevention, strongest first"));
    assert!(text.contains("PES-OBS-001"), "related standard should be found by keyword: {text}");
}

#[test]
fn map_and_context_find_relevant_code() {
    let (home, _ws, dir) = project();
    std::fs::create_dir_all(dir.join("src/Billing")).unwrap();
    std::fs::write(
        dir.join("src/Billing/InvoiceService.cs"),
        "namespace Shop.Billing;\npublic class InvoiceService { public decimal Total() => 1; }\n",
    )
    .unwrap();
    std::fs::write(dir.join("src/Program.cs"), "using Shop.Billing;\nvar app = B.Build();\napp.MapGet(\"/api/invoices\", () => 1);\n")
        .unwrap();
    std::fs::write(dir.join("src/Other.cs"), "namespace Shop.Other;\npublic class Unrelated {}\n").unwrap();

    let map = pes(home.path(), &["map", "--path", s(&dir)]);
    assert_eq!(map.code(), 0);
    assert!(map.stdout().contains("GET    /api/invoices"), "{}", map.stdout());
    assert!(map.stdout().contains("class InvoiceService"), "{}", map.stdout());

    let ctx = pes(home.path(), &["context", "change invoice total calculation", "--path", s(&dir)]);
    assert_eq!(ctx.code(), 0);
    let out = ctx.stdout();
    assert!(out.contains("src/Billing/InvoiceService.cs"), "{out}");
    assert!(!out.contains("src/Other.cs"), "{out}");
    assert!(out.contains("pes validate"), "{out}");
}

#[test]
fn metrics_store_only_provided_values() {
    let (home, _ws, dir) = project();
    let rec = pes(
        home.path(),
        &["metrics", "record", "--agent", "agent-a", "--task", "t1", "--input-tokens", "1000", "--accepted", "true", "--path", s(&dir)],
    );
    assert_eq!(rec.code(), 0, "{}{}", rec.stdout(), rec.stderr());
    let rep = pes(home.path(), &["metrics", "report", "--path", s(&dir)]);
    let out = rep.stdout();
    assert!(out.contains("agent-a: 1 task"), "{out}");
    assert!(out.contains("input 1000"), "{out}");
    assert!(out.contains("cost USD n/a"), "cost was never provided: {out}");
}

#[test]
fn update_shows_impact_first_and_applies_only_on_request() {
    let (home, _ws, dir) = project();
    let first = pes(home.path(), &["update", "--path", s(&dir)]);
    assert_eq!(first.code(), 0, "{}{}", first.stdout(), first.stderr());
    assert!(first.stdout().contains("Already up to date"), "{}", first.stdout());

    // A newer catalogue adds a mandatory rule.
    std::fs::write(
        home.path().join("standards/mini/no-todo.md"),
        "+++\nid = \"PES-MINI-002\"\nname = \"No TODO markers\"\ncategory = \"mini\"\nlevel = \"mandatory\"\nlayer = \"static\"\nsummary = \"s\"\napplies_to = [\"mini\"]\nversion = \"1.0.0\"\nexceptions = \"none\"\n+++\n## Rationale\nr\n## Correct\nc\n## Incorrect\ni\n",
    )
    .unwrap();
    let lock_before = std::fs::read_to_string(dir.join(".pes/standards.lock.toml")).unwrap();
    let preview = pes(home.path(), &["update", "--path", s(&dir)]);
    let out = preview.stdout();
    assert!(out.contains("BREAKING PES-MINI-002"), "{out}");
    assert!(out.contains("Nothing was changed"), "{out}");
    assert_eq!(std::fs::read_to_string(dir.join(".pes/standards.lock.toml")).unwrap(), lock_before);

    let applied = pes(home.path(), &["update", "--path", s(&dir), "--apply"]);
    assert_eq!(applied.code(), 0, "{}{}", applied.stdout(), applied.stderr());
    assert!(std::fs::read_to_string(dir.join(".pes/standards.lock.toml")).unwrap().contains("PES-MINI-002"));
    assert!(pes(home.path(), &["update", "--path", s(&dir)]).stdout().contains("Already up to date"));
}

#[test]
fn doctor_is_clean_on_fresh_project_and_flags_drift() {
    let (home, _ws, dir) = project();
    let d = pes(home.path(), &["doctor", "--path", s(&dir)]);
    assert_eq!(d.code(), 0, "{}", d.stdout());
    std::fs::write(dir.join("CLAUDE.md"), "stale\n").unwrap();
    let d2 = pes(home.path(), &["doctor", "--path", s(&dir)]);
    assert_eq!(d2.code(), 1);
    assert!(d2.stdout().contains("pes sync"), "{}", d2.stdout());
}

#[test]
fn validate_outside_a_project_explains_what_to_do() {
    let home = make_home();
    let empty = tempfile::tempdir().unwrap();
    let v = pes(home.path(), &["validate", "--path", s(empty.path())]);
    assert_eq!(v.code(), 2);
    assert!(v.stderr().contains("Is this a PES project"), "{}", v.stderr());
}

#[test]
fn json_output_is_machine_readable() {
    let (home, _ws, dir) = project();
    std::fs::write(dir.join("src/notes.txt"), "FIXME\n").unwrap();
    let v = pes(home.path(), &["validate", "--path", s(&dir), "--format", "json"]);
    let parsed: serde_json::Value = serde_json::from_str(&v.stdout()).unwrap();
    assert_eq!(parsed["ok"], false);
    assert!(parsed["standards_failed"].as_array().unwrap().iter().any(|x| x == "PES-MINI-001"));
}

#[test]
fn real_content_catalogue_is_consistent() {
    let v = pes(&repo_root(), &["standards", "verify"]);
    assert_eq!(v.code(), 0, "catalogue problems:\n{}", v.stdout());
}

#[test]
fn adopt_puts_an_existing_repo_under_pes_without_touching_code() {
    let home = make_home();
    let ws = tempfile::tempdir().unwrap();
    let repo = ws.path().join("legacy");
    std::fs::create_dir_all(repo.join("app/src")).unwrap();
    std::fs::write(repo.join("app/thing.mini"), "x").unwrap();
    std::fs::write(repo.join("app/src/notes.txt"), "FIXME old debt\n").unwrap();
    std::fs::write(repo.join("README.md"), "# Legacy\n\n## Test\n\nrun it\n").unwrap();
    std::fs::write(repo.join("AGENTS.md"), "my own notes\n").unwrap();

    let r = pes(home.path(), &["adopt", "--path", s(&repo), "--name", "Legacy", "--baseline"]);
    assert_eq!(r.code(), 0, "{}{}", r.stdout(), r.stderr());
    assert!(r.stdout().contains("mini"), "{}", r.stdout());
    assert!(repo.join(".pes/pes.toml").exists());
    assert_eq!(std::fs::read_to_string(repo.join("AGENTS.md")).unwrap(), "my own notes\n", "existing files are never overwritten");
    assert_eq!(std::fs::read_to_string(repo.join("app/src/notes.txt")).unwrap(), "FIXME old debt\n");
    let exceptions = std::fs::read_to_string(repo.join(".pes/exceptions.toml")).unwrap();
    assert!(exceptions.contains("PES-MINI-001"), "{exceptions}");

    // Existing debt is exempt; the project is green and tracked.
    let v = pes(home.path(), &["validate", "--path", s(&repo), "--all"]);
    assert_eq!(v.code(), 0, "{}", v.stdout());
    assert!(v.stdout().contains("EXEMPT PES-MINI-001"));

    // The baseline covers only what failed then: the same mistake in another file still fails.
    std::fs::write(
        repo.join("app/src/new.txt"),
        "FIXME new debt
",
    )
    .unwrap();
    let v = pes(home.path(), &["validate", "--path", s(&repo)]);
    assert_eq!(v.code(), 1, "{}", v.stdout());
    assert!(v.stdout().contains("app/src/new.txt:1"), "{}", v.stdout());
    std::fs::remove_file(repo.join("app/src/new.txt")).unwrap();

    // The entry has a ceiling: one more problem inside the listed file fails too.
    assert!(exceptions.contains("max = 1"), "{exceptions}");
    std::fs::write(
        repo.join("app/src/notes.txt"),
        "FIXME old debt
FIXME one more
",
    )
    .unwrap();
    let v = pes(home.path(), &["validate", "--path", s(&repo)]);
    assert_eq!(v.code(), 1, "{}", v.stdout());
    assert!(v.stdout().contains("the baseline allows 1: 1 new"), "{}", v.stdout());
    std::fs::write(
        repo.join("app/src/notes.txt"),
        "FIXME old debt
",
    )
    .unwrap();

    // sync refuses to overwrite a hand-written AGENTS.md unless forced.
    assert_eq!(pes(home.path(), &["sync", "--path", s(&repo)]).code(), 1);
    assert_eq!(std::fs::read_to_string(repo.join("AGENTS.md")).unwrap(), "my own notes\n");
    assert_eq!(pes(home.path(), &["sync", "--path", s(&repo), "--force"]).code(), 0);

    let again = pes(home.path(), &["adopt", "--path", s(&repo)]);
    assert_eq!(again.code(), 2);
    assert!(again.stderr().contains("already a PES project"));
}

fn git_in(dir: &Path, args: &[&str]) {
    let ok =
        Command::new("git").args(["-c", "user.name=t", "-c", "user.email=t@t"]).args(args).current_dir(dir).status().unwrap().success();
    assert!(ok, "git {args:?} failed");
}

#[test]
fn gate_reports_stages_and_diff_review() {
    let (home, _ws, dir) = project();
    git_in(&dir, &["init", "-q"]);
    git_in(&dir, &["add", "."]);
    git_in(&dir, &["commit", "-q", "-m", "init"]);
    let clean = pes(home.path(), &["gate", "--path", s(&dir)]);
    assert_eq!(clean.code(), 0, "{}", clean.stdout());
    assert!(clean.stdout().contains("Diff review") && clean.stdout().contains("PASS"), "{}", clean.stdout());

    // Source change without a test, plus a violation: the gate fails and the diff note appears.
    std::fs::write(dir.join("src/notes.txt"), "FIXME\n").unwrap();
    std::fs::write(dir.join("src/Thing.cs"), "namespace X; public class Thing {}\n").unwrap();
    let bad = pes(home.path(), &["gate", "--path", s(&dir)]);
    assert_eq!(bad.code(), 1);
    let out = bad.stdout();
    assert!(out.contains("PES-TEST-004"), "{out}");
    assert!(out.contains("FAIL"), "{out}");
}

#[test]
fn arch_graph_finds_cycles_and_c4_documents_the_project() {
    let (home, _ws, dir) = project();
    std::fs::create_dir_all(dir.join("src/a")).unwrap();
    std::fs::create_dir_all(dir.join("src/b")).unwrap();
    std::fs::write(dir.join("src/a/x.ts"), "import { y } from '../b/y';\nexport const x = 1;\n").unwrap();
    std::fs::write(dir.join("src/b/y.ts"), "import { x } from '../a/x';\nexport const y = 1;\n").unwrap();
    let g = pes(home.path(), &["arch", "graph", "--path", s(&dir), "--depth", "2", "--fail-on-cycle"]);
    assert_eq!(g.code(), 1, "{}", g.stdout());
    assert!(g.stdout().contains("src/a <-> src/b"), "{}", g.stdout());

    let c4 = pes(home.path(), &["arch", "c4", "--path", s(&dir), "--write"]);
    assert_eq!(c4.code(), 0, "{}{}", c4.stdout(), c4.stderr());
    let doc = std::fs::read_to_string(dir.join("docs/architecture/overview.md")).unwrap();
    assert!(doc.contains("C4Container") && doc.contains("## Data flow") && doc.contains("Dependency cycles"), "{doc}");
}

#[test]
fn prompt_layers_keep_the_prefix_stable_across_tasks() {
    let (home, _ws, dir) = project();
    let first = pes(home.path(), &["prompt", "add invoice totals", "--path", s(&dir), "--summary", "--check-prefix"]);
    assert_eq!(first.code(), 0, "{}", first.stderr());
    assert!(first.stdout().contains("prefix hash"), "{}", first.stdout());
    assert!(first.stderr().contains("first run"), "{}", first.stderr());
    let second = pes(home.path(), &["prompt", "a completely different task", "--path", s(&dir), "--summary", "--check-prefix"]);
    assert!(second.stderr().contains("UNCHANGED"), "{}", second.stderr());
    std::fs::write(dir.join("src/New.cs"), "namespace N; public class NewThing {}\n").unwrap();
    let third = pes(home.path(), &["prompt", "x task", "--path", s(&dir), "--summary", "--check-prefix"]);
    assert!(third.stderr().contains("CHANGED"), "map changed so the prefix must change: {}", third.stderr());
    let full = pes(home.path(), &["prompt", "add invoice totals", "--path", s(&dir)]);
    let out = full.stdout();
    assert!(out.find("pes-layer: instructions").unwrap() < out.find("pes-layer: task-context").unwrap());
}

#[test]
fn workspace_plans_cross_repo_tasks_with_worktrees() {
    let home = make_home();
    let ws = tempfile::tempdir().unwrap();
    for n in ["api", "web"] {
        let p = ws.path().join(n);
        std::fs::create_dir_all(&p).unwrap();
        git_in(&p, &["init", "-q"]);
        std::fs::write(p.join("README.md"), n).unwrap();
        git_in(&p, &["add", "."]);
        git_in(&p, &["commit", "-q", "-m", "init"]);
    }
    assert_eq!(pes(home.path(), &["workspace", "init", "--path", s(ws.path()), "--name", "shop"]).code(), 0);
    let file = ws.path().join("pes-workspace.toml");
    let original = std::fs::read_to_string(&file).unwrap();
    let (head, tail) = original.rsplit_once("depends_on = []").unwrap();
    let text = format!("{head}depends_on = [\"api\"]{tail}");
    std::fs::write(&file, text).unwrap();
    let aff = pes(home.path(), &["workspace", "affected", "api", "--path", s(ws.path())]);
    assert_eq!(aff.stdout().trim(), "api -> web", "{}", aff.stdout());
    let t = pes(
        home.path(),
        &["workspace", "task", "Add pagination", "--repos", "api", "--branch", "task/pagination", "--worktrees", "--path", s(ws.path())],
    );
    assert_eq!(t.code(), 0, "{}{}", t.stdout(), t.stderr());
    assert!(ws.path().join(".worktrees/add-pagination/web/README.md").exists());
    assert!(ws.path().join("tasks/001-add-pagination.md").exists());
    let st = pes(home.path(), &["workspace", "status", "--path", s(ws.path())]);
    assert!(st.stdout().contains("api") && st.stdout().contains("web"));
}

#[test]
fn mcp_server_answers_tool_calls_by_running_the_cli() {
    use std::io::{Read, Write};
    use std::process::Stdio;
    let (home, _ws, dir) = project();
    let mut child = Command::new(env!("CARGO_BIN_EXE_pes"))
        .arg("mcp")
        .env("PES_HOME", home.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    let call = serde_json::json!({"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"pes_validate","arguments":{"path": dir.to_str().unwrap(), "phase":"fast"}}});
    writeln!(stdin, "{}", serde_json::json!({"jsonrpc":"2.0","id":1,"method":"tools/list"})).unwrap();
    writeln!(stdin, "{}", call).unwrap();
    drop(stdin);
    let mut out = String::new();
    child.stdout.take().unwrap().read_to_string(&mut out).unwrap();
    child.wait().unwrap();
    let lines: Vec<serde_json::Value> = out.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0]["result"]["tools"].as_array().unwrap().len() >= 6);
    let text = lines[1]["result"]["content"][0]["text"].as_str().unwrap();
    assert!(text.contains("Result: OK") && text.contains("exit code 0"), "{text}");
    assert_eq!(lines[1]["result"]["isError"], false);
}

#[test]
fn observability_profile_switches_on_standards_and_unknown_ids_fail() {
    let home = make_home();
    std::fs::copy(repo_root().join("profiles/observability.toml"), home.path().join("profiles/observability.toml")).unwrap();
    let ws = tempfile::tempdir().unwrap();
    let dir = ws.path().join("p");
    let r = pes(
        home.path(),
        &["create", "--stack", "mini-app", "--name", "Obs", "--dir", s(&dir), "--yes", "--no-setup", "--observability", "production"],
    );
    assert_eq!(r.code(), 0, "{}{}", r.stdout(), r.stderr());
    let agents = std::fs::read_to_string(dir.join("AGENTS.md")).unwrap();
    assert!(agents.contains("Observability (production)"), "{agents}");
    let lock = std::fs::read_to_string(dir.join(".pes/standards.lock.toml")).unwrap();
    assert!(lock.contains("PES-OBS-003"), "production opts into OpenTelemetry (contextual): {lock}");
    let bad = pes(
        home.path(),
        &[
            "create",
            "--stack",
            "mini-app",
            "--name",
            "X",
            "--dir",
            s(&ws.path().join("q")),
            "--yes",
            "--no-setup",
            "--observability",
            "nope",
        ],
    );
    assert_eq!(bad.code(), 2);
    assert!(bad.stderr().contains("available:"), "{}", bad.stderr());
}

#[test]
fn update_applies_guarded_plugin_migrations() {
    let (home, _ws, dir) = project();
    // The plugin ships a newer version with a migration that adds a file and edits another.
    let manifest = home.path().join("plugins/mini/plugin.toml");
    std::fs::write(&manifest, std::fs::read_to_string(&manifest).unwrap().replace("version = \"0.1.0\"", "version = \"0.2.0\"")).unwrap();
    std::fs::create_dir_all(home.path().join("plugins/mini/migrations")).unwrap();
    std::fs::write(
        home.path().join("plugins/mini/migrations/0001.toml"),
        "from = \"0.1.0\"\nto = \"0.2.0\"\ndescription = \"add changelog, retitle notes\"\n\n[[step]]\nop = \"write_if_missing\"\npath = \"CHANGELOG.md\"\ncontent = \"# Changelog\\n\"\n\n[[step]]\nop = \"replace\"\npath = \"src/notes.txt\"\nfrom = \"hello\"\nto = \"hello v2\"\n\n[[step]]\nop = \"replace\"\npath = \"README.md\"\nfrom = \"text that was customised away\"\nto = \"x\"\n",
    )
    .unwrap();
    let preview = pes(home.path(), &["update", "--path", s(&dir)]);
    assert!(preview.stdout().contains("add changelog, retitle notes"), "{}", preview.stdout());
    assert!(!dir.join("CHANGELOG.md").exists(), "preview changes nothing");
    let applied = pes(home.path(), &["update", "--path", s(&dir), "--apply"]);
    assert_eq!(applied.code(), 0, "{}{}", applied.stdout(), applied.stderr());
    assert!(dir.join("CHANGELOG.md").exists());
    assert!(std::fs::read_to_string(dir.join("src/notes.txt")).unwrap().contains("hello v2"));
    assert!(applied.stdout().contains("skipped"), "customised file is left alone: {}", applied.stdout());
    assert!(std::fs::read_to_string(dir.join(".pes/pes.toml")).unwrap().contains("mini = \"0.2.0\""));
    assert!(pes(home.path(), &["update", "--path", s(&dir)]).stdout().contains("Already up to date"));
}

#[test]
fn real_content_evals_are_listed() {
    let v = pes(&repo_root(), &["eval", "list"]);
    assert_eq!(v.code(), 0);
    assert!(v.stdout().contains("dotnet-add-delete-endpoint") && v.stdout().contains("angular-fix-unsafe-html"), "{}", v.stdout());
}

/// Full generation proof for every stack. Slow and needs the toolchains, so it is opt-in:
/// `PES_E2E=1 cargo test -p pes-cli e2e -- --nocapture`. CI runs it on all three operating systems.
#[test]
fn e2e_generated_projects_build_test_and_validate() {
    if std::env::var_os("PES_E2E").is_none() {
        eprintln!("skipped: set PES_E2E=1 to generate, build and test every stack");
        return;
    }
    let stacks = std::env::var("PES_E2E_STACKS").unwrap_or_else(|_| "dotnet-api,dotnet-worker,dotnet-cli,angular,react,vue,svelte,dotnet-angular,node-api,node-cli,node-worker,python-service,python-cli,python-data,rust-cli,rust-service,rust-worker,go-cli,go-service,go-worker,infra-baseline".into());
    for stack in stacks.split(',') {
        let ws = tempfile::tempdir().unwrap();
        let dir = ws.path().join("demo");
        let r = pes(&repo_root(), &["create", "--stack", stack, "--name", "Demo", "--dir", s(&dir), "--yes", "--verify"]);
        assert_eq!(r.code(), 0, "stack {stack} failed:\n{}\n{}", r.stdout(), r.stderr());
        assert!(r.stdout().contains("Result: OK"), "stack {stack}: {}", r.stdout());
    }
}

#[test]
fn external_skills_manifest_is_pinned_and_listed_for_a_project() {
    let (home, _ws, dir) = project();
    std::fs::create_dir_all(home.path().join("skills")).unwrap();
    std::fs::copy(repo_root().join("skills/external.toml"), home.path().join("skills/external.toml")).unwrap();
    let v = pes(home.path(), &["skills", "list", "--path", s(&dir)]);
    assert_eq!(v.code(), 0, "{}{}", v.stdout(), v.stderr());
    assert!(v.stdout().contains("cloudflare-security-audit") && v.stdout().contains("missing"), "{}", v.stdout());
    assert!(!v.stdout().contains("taste-skill"), "frontend skills must not apply to a non-frontend project: {}", v.stdout());
    let unknown = pes(home.path(), &["skills", "install", "nope", "--path", s(&dir)]);
    assert_ne!(unknown.code(), 0);
}

fn with_baseline(max: usize, notes: &str) -> (tempfile::TempDir, tempfile::TempDir, std::path::PathBuf) {
    let (home, ws, dir) = project();
    std::fs::write(dir.join("src/notes.txt"), notes).unwrap();
    std::fs::write(
        dir.join(".pes/exceptions.toml"),
        format!(
            "[[exception]]
standard = \"PES-MINI-001\"
check = \"mini.no-fixme\"
paths = [\"src/notes.txt\"]
reason = \"baseline\"
date = \"2026-01-01\"
max = {max}
"
        ),
    )
    .unwrap();
    (home, ws, dir)
}

#[test]
fn ratchet_lowers_the_baseline_and_drops_fixed_entries() {
    let (home, _ws, dir) = with_baseline(
        3,
        "FIXME a
FIXME b
",
    );
    let v = pes(home.path(), &["validate", "--path", s(&dir)]);
    assert_eq!(v.code(), 0, "{}", v.stdout());
    assert!(v.stdout().contains("Baseline can shrink (1 entries)"), "{}", v.stdout());
    assert_eq!(pes(home.path(), &["gate", "--path", s(&dir), "--skip-diff"]).code(), 1, "a stale ceiling blocks the gate");

    assert_eq!(pes(home.path(), &["ratchet", "--path", s(&dir), "--dry-run"]).code(), 0);
    assert!(std::fs::read_to_string(dir.join(".pes/exceptions.toml")).unwrap().contains("max = 3"), "dry run writes nothing");

    assert_eq!(pes(home.path(), &["ratchet", "--path", s(&dir)]).code(), 0);
    assert!(std::fs::read_to_string(dir.join(".pes/exceptions.toml")).unwrap().contains("max = 2"));
    assert_eq!(pes(home.path(), &["gate", "--path", s(&dir), "--skip-diff"]).code(), 0);

    std::fs::write(
        dir.join("src/notes.txt"),
        "clean
",
    )
    .unwrap();
    assert_eq!(pes(home.path(), &["ratchet", "--path", s(&dir)]).code(), 0);
    assert!(!std::fs::read_to_string(dir.join(".pes/exceptions.toml")).unwrap().contains("PES-MINI-001"));
    assert_eq!(pes(home.path(), &["validate", "--path", s(&dir)]).code(), 0);
}

#[test]
fn ratchet_never_raises_the_ceiling() {
    let (home, _ws, dir) = with_baseline(
        1,
        "FIXME a
FIXME b
FIXME c
",
    );
    let v = pes(home.path(), &["validate", "--path", s(&dir)]);
    assert_eq!(v.code(), 1, "{}", v.stdout());
    assert!(v.stdout().contains("the baseline allows 1: 2 new"), "{}", v.stdout());
    assert_eq!(pes(home.path(), &["ratchet", "--path", s(&dir)]).code(), 0);
    assert!(std::fs::read_to_string(dir.join(".pes/exceptions.toml")).unwrap().contains("max = 1"));
}
