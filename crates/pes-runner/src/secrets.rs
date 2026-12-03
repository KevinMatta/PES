//! Built-in secret detection: high-signal patterns only, to keep false positives low.
//! A line containing `pes:allow-secret` is ignored. This complements, not replaces,
//! a dedicated scanner in CI.

use regex::Regex;
use std::path::Path;
use std::sync::OnceLock;

struct Rule {
    name: &'static str,
    re: Regex,
}

fn rules() -> &'static [Rule] {
    static RULES: OnceLock<Vec<Rule>> = OnceLock::new();
    RULES.get_or_init(|| {
        let defs: [(&str, &str); 7] = [
            ("AWS access key id", r"\b(AKIA|ASIA)[0-9A-Z]{16}\b"),
            ("private key block", r"-----BEGIN (RSA |EC |DSA |OPENSSH |PGP )?PRIVATE KEY"),
            ("GitHub token", r"\bgh[pousr]_[A-Za-z0-9]{36,}\b"),
            ("Slack token", r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b"),
            ("Google API key", r"\bAIza[0-9A-Za-z_\-]{35}\b"),
            ("Anthropic/OpenAI style key", r"\bsk-(ant-)?[A-Za-z0-9_\-]{32,}\b"),
            (
                "hard-coded credential",
                r#"(?i)\b(password|passwd|secret|api[_-]?key|access[_-]?token|client[_-]?secret)\b\s*[:=]\s*["'][^"'\s$<{]{12,}["']"#,
            ),
        ];
        defs.iter().filter_map(|(name, pat)| Regex::new(pat).ok().map(|re| Rule { name, re })).collect()
    })
}

const PLACEHOLDERS: [&str; 6] = ["changeme", "example", "your-", "placeholder", "dummy", "xxxxx"];

/// `(line, description)` for every suspicious line in the file. Binary/huge files are skipped.
pub fn scan_file(path: &Path) -> Vec<(usize, String)> {
    let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
    if name.ends_with(".lock") || name == "package-lock.json" || name.ends_with(".env.example") || name.ends_with(".md") {
        return Vec::new();
    }
    let Ok(meta) = std::fs::metadata(path) else { return Vec::new() };
    if meta.len() > 1_000_000 {
        return Vec::new();
    }
    let Ok(text) = std::fs::read_to_string(path) else { return Vec::new() };
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        if line.contains("pes:allow-secret") {
            continue;
        }
        let lower = line.to_ascii_lowercase();
        for rule in rules() {
            if rule.re.is_match(line) {
                if rule.name == "hard-coded credential" && PLACEHOLDERS.iter().any(|p| lower.contains(p)) {
                    continue;
                }
                out.push((i + 1, rule.name.to_string()));
                break;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scan_text(text: &str) -> Vec<(usize, String)> {
        let dir = tempfile::tempdir().unwrap();
        let p = dir.path().join("a.cs");
        std::fs::write(&p, text).unwrap();
        scan_file(&p)
    }

    #[test]
    fn detects_aws_key_and_credentials() {
        assert_eq!(scan_text("var k = \"AKIAABCDEFGHIJKLMNOP\";").len(), 1);
        assert_eq!(scan_text("password = \"hunter2hunter2hunter2\"").len(), 1);
    }

    #[test]
    fn ignores_placeholders_and_allow_marker() {
        assert!(scan_text("password = \"changeme-changeme\"").is_empty());
        assert!(scan_text("password = \"hunter2hunter2hunter2\" // pes:allow-secret").is_empty());
        assert!(scan_text("password = Environment.Get(\"X\")").is_empty());
    }
}
