#![allow(clippy::unwrap_used, clippy::expect_used)]
//! Deterministic checks on what `pes create` writes: every stack, generated twice, must give the
//! same bytes, and those bytes must match the manifest committed in `tests/golden/`. A template
//! change therefore shows up in review as a list of files whose checksum moved.
//!
//! Review the diff of the manifests, then refresh them with
//! `PES_UPDATE_GOLDEN=1 cargo test -p pes-cli --test golden`.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn pes(args: &[&str]) -> String {
    let out = Command::new(env!("CARGO_BIN_EXE_pes")).args(args).env("PES_HOME", repo_root()).env_remove("PES_PACKS").output().unwrap();
    assert!(out.status.success(), "pes {args:?}: {}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

/// `path  checksum` for every generated file, sorted, with line endings normalised.
fn generate(stack: &str, architecture: Option<&str>) -> String {
    let dir = tempfile::tempdir().unwrap();
    let target = dir.path().join("Demo");
    let mut args = vec!["create", "--stack", stack, "--name", "Demo", "--dir", target.to_str().unwrap(), "--yes", "--no-setup"];
    if let Some(a) = architecture {
        args.extend(["--architecture", a]);
    }
    pes(&args);
    let mut lines = Vec::new();
    let mut stack_dirs = vec![target.clone()];
    while let Some(d) = stack_dirs.pop() {
        for e in std::fs::read_dir(&d).unwrap() {
            let e = e.unwrap();
            if e.file_type().unwrap().is_dir() {
                if e.file_name() != ".git" {
                    stack_dirs.push(e.path());
                }
                continue;
            }
            let text = std::fs::read(e.path()).unwrap();
            let text: Vec<u8> = String::from_utf8_lossy(&text).replace("\r\n", "\n").into_bytes();
            let rel = e.path().strip_prefix(&target).unwrap().to_string_lossy().replace(std::path::MAIN_SEPARATOR, "/");
            let sum: String = Sha256::digest(&text).iter().take(8).map(|b| format!("{b:02x}")).collect();
            lines.push(format!("{sum}  {rel}"));
        }
    }
    lines.sort_by(|a, b| a[18..].cmp(&b[18..]));
    lines.join("\n") + "\n"
}

fn stacks() -> Vec<(String, Option<&'static str>)> {
    let mut all: Vec<(String, Option<&'static str>)> =
        pes(&["info", "stacks"]).lines().filter_map(|l| l.split_whitespace().next()).map(|s| (s.to_string(), None)).collect();
    for architecture in ["service", "clean", "vertical-slice", "modular-monolith"] {
        all.push(("dotnet-api".into(), Some(architecture)));
    }
    all
}

#[test]
fn every_stack_generates_the_same_files_as_the_committed_manifest() {
    let golden = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    let update = std::env::var_os("PES_UPDATE_GOLDEN").is_some();
    std::fs::create_dir_all(&golden).unwrap();
    let mut wrong = Vec::new();
    for (stack, architecture) in stacks() {
        let first = generate(&stack, architecture);
        assert_eq!(first, generate(&stack, architecture), "{stack}: two runs differ, generation is not deterministic");
        let file = golden.join(format!("{stack}{}.txt", architecture.map(|a| format!("@{a}")).unwrap_or_default()));
        if update {
            std::fs::write(&file, &first).unwrap();
            continue;
        }
        let committed = std::fs::read_to_string(&file).unwrap_or_default().replace("\r\n", "\n");
        if committed != first {
            let changed: Vec<&str> = first.lines().filter(|l| !committed.lines().any(|c| c == *l)).take(5).collect();
            wrong.push(format!("{stack}: {} file(s) differ, e.g. {changed:?}", changed.len()));
        }
    }
    assert!(wrong.is_empty(), "generated files moved (review, then PES_UPDATE_GOLDEN=1):\n{}", wrong.join("\n"));
}
