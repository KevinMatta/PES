//! Dependency rules between layers, checked on the source text.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

fn rust_files(root: &Path) -> io::Result<Vec<PathBuf>> {
    if root.is_file() {
        return Ok(vec![root.to_path_buf()]);
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(rust_files(&path)?);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            files.push(path);
        }
    }
    Ok(files)
}

fn assert_no_reference(relative_path: &str, forbidden: &[&str]) -> io::Result<()> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join(relative_path);
    for file in rust_files(&root)? {
        let source = fs::read_to_string(&file)?;
        for token in forbidden {
            assert!(
                !source.contains(token),
                "{} must not reference `{token}`",
                file.display()
            );
        }
    }
    Ok(())
}

#[test]
fn domain_must_not_depend_on_http_or_problem_details() -> io::Result<()> {
    assert_no_reference("src/domain.rs", &["axum", "crate::http", "crate::problem"])
}

#[test]
fn validation_must_not_depend_on_http() -> io::Result<()> {
    assert_no_reference("src/validation.rs", &["axum", "crate::http"])
}

#[test]
fn http_must_not_depend_on_process_concerns() -> io::Result<()> {
    assert_no_reference(
        "src/http",
        &["crate::config", "crate::telemetry", "crate::shutdown"],
    )
}
