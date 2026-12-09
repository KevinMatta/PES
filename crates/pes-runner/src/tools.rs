use pes_plugin::ToolReq;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn find(name: &str) -> Option<PathBuf> {
    which::which(name).ok()
}

#[derive(Debug, Clone)]
pub struct ToolStatus {
    pub name: String,
    pub found: bool,
    pub version: Option<String>,
    /// False when found but older than `min_major`.
    pub ok: bool,
    pub message: String,
}

/// Probe a tool: presence, version, and minimum major version.
pub fn check_tool(req: &ToolReq) -> ToolStatus {
    let Some(path) = find(&req.name) else {
        let hint = req.install_hint.clone().unwrap_or_default();
        return ToolStatus {
            name: req.name.clone(),
            found: false,
            version: None,
            ok: false,
            message: format!("not found ({}). {hint}", req.purpose).trim().to_string(),
        };
    };
    let output = Command::new(path).args(&req.version_args).stdin(Stdio::null()).output().ok();
    let raw = output
        .map(|o| {
            let mut s = String::from_utf8_lossy(&o.stdout).to_string();
            s.push_str(&String::from_utf8_lossy(&o.stderr));
            s
        })
        .unwrap_or_default();
    let version = raw.lines().find(|l| !l.trim().is_empty()).map(|l| l.trim().to_string());
    let major = version.as_deref().and_then(parse_major);
    let ok = match (req.min_major, major) {
        (Some(min), Some(m)) => m >= min,
        (Some(_), None) => false,
        (None, _) => true,
    };
    let message = if ok {
        format!("{} ({})", version.clone().unwrap_or_default(), req.purpose)
    } else {
        format!(
            "version {} is older than required major {} ({})",
            version.clone().unwrap_or_else(|| "unknown".into()),
            req.min_major.unwrap_or(0),
            req.purpose
        )
    };
    ToolStatus { name: req.name.clone(), found: true, version, ok, message }
}

/// First run of digits in the string, e.g. "v24.18.0" -> 24, "git version 2.55" -> 2.
fn parse_major(s: &str) -> Option<u64> {
    let digits: String = s.chars().skip_while(|c| !c.is_ascii_digit()).take_while(|c| c.is_ascii_digit()).collect();
    digits.parse().ok()
}

/// The program a failed command could not find, as opposed to a program that ran and failed.
pub fn missing_program(output: &str) -> Option<String> {
    const SIGNS: [&str; 5] = [
        r"Failed to spawn: `([^`]+)`\s+Caused by: program not found",
        r"(?m)^[^\n]*python[^\n:]*: No module named ([\w.-]+)\s*$",
        r"(?m)^error: no such (?:command|subcommand): `([^`]+)`",
        r"(?m)^'([^'\n]+)' is not recognized as an internal or external command",
        r"(?m)^(?:/bin/)?(?:ba)?sh: (?:line )?(?:\d+: )?([^:\n]+): (?:command )?not found",
    ];
    SIGNS.iter().find_map(|sign| {
        let captures = regex::Regex::new(sign).ok()?.captures(output)?;
        Some(captures.get(1)?.as_str().to_string())
    })
}

#[cfg(test)]
mod missing_program_tests {
    use super::missing_program;

    #[test]
    fn recognises_a_tool_that_is_not_installed() {
        let uv = "error: Failed to spawn: `ruff`\n  Caused by: program not found";
        let module = "C:\\x\\python.exe: No module named mypy";
        assert_eq!(missing_program(uv).as_deref(), Some("ruff"));
        assert_eq!(missing_program(module).as_deref(), Some("mypy"));
    }

    #[test]
    fn a_failing_test_that_cannot_import_the_app_is_still_a_failure() {
        let output = "E   ModuleNotFoundError: No module named 'myapp'\n1 failed";
        assert_eq!(missing_program(output), None);
        assert_eq!(missing_program("3 failed, 2 passed"), None);
    }
}

#[cfg(test)]
mod tests {
    use super::parse_major;

    #[test]
    fn parses_major_versions() {
        assert_eq!(parse_major("v24.18.0"), Some(24));
        assert_eq!(parse_major("10.0.301"), Some(10));
        assert_eq!(parse_major("rustc 1.97.1"), Some(1));
        assert_eq!(parse_major("none"), None);
    }
}
