use crate::app::App;
use crate::cli::AdoptArgs;
use anyhow::{bail, Result};
use pes_agents::KNOWN_AGENTS;
use pes_core::fs::{list_files, today};
use pes_core::{CheckResult, Status, PES_DIR};
use pes_generate::{adopt_plan, write_missing, AdoptRequest};
use pes_plugin::Phase;
use pes_runner::{load_project, run, RunOptions};
use std::collections::{BTreeMap, BTreeSet};

pub fn run_adopt(app: &App, a: AdoptArgs) -> Result<i32> {
    if a.path.join(PES_DIR).join("pes.toml").exists() {
        bail!("{} is already a PES project (use `pes update` / `pes sync`)", a.path.display());
    }
    for ag in &a.agents {
        if !KNOWN_AGENTS.contains(&ag.as_str()) {
            bail!("unknown agent '{ag}' (known: {})", KNOWN_AGENTS.join(", "));
        }
    }
    let root = a.path.canonicalize()?;
    let name =
        a.name.clone().unwrap_or_else(|| root.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "project".into()));
    let mut detected = app.plugins.detect(&list_files(&root));
    for spec in &a.ecosystems {
        let (plugin, dir) = spec.split_once(':').unwrap_or((spec.as_str(), "."));
        if app.plugins.get(plugin).is_none() {
            bail!("unknown ecosystem '{plugin}' (see `pes info plugins`)");
        }
        detected.retain(|d| d.plugin != plugin);
        detected.push(pes_plugin::Detected { plugin: plugin.to_string(), dir: dir.to_string(), marker: "(--ecosystem)".into() });
    }
    println!("Detected:");
    for d in &detected {
        println!("  {:<10} in {} (marker {})", d.plugin, d.dir, d.marker);
    }
    let parts: Vec<(String, String)> = detected.iter().map(|d| (d.plugin.clone(), d.dir.clone())).collect();
    let (sources, notes) = code_folders(&list_files(&root), &parts);
    for note in &notes {
        println!("  note: {note}");
    }
    let req = AdoptRequest {
        sources,
        bundle: &app.bundle,
        registry: &app.registry,
        plugins: &app.plugins,
        name: &name,
        profile: a.profile.as_deref(),
        detected: parts,
        agents: a.agents.clone(),
        ci: a.ci.clone(),
        quality: "standard".into(),
        security: "baseline".into(),
        observability: a.observability.clone(),
        testing: None,
    };
    let plan = adopt_plan(&req)?;
    println!("Profile: {}", plan.profile.id);
    if a.dry_run {
        for f in plan.files.keys() {
            println!("  would write {f}");
        }
        return Ok(0);
    }
    let (written, skipped) = write_missing(&plan, &root)?;
    for f in &written {
        println!("  wrote   {f}");
    }
    for f in &skipped {
        println!("  exists  {f} (left untouched)");
    }
    if skipped.iter().any(|f| f == "AGENTS.md" || f == "CLAUDE.md") {
        println!("\nYour existing AGENTS.md/CLAUDE.md were kept. Move project-specific guidance into .pes/instructions/project.md,");
        println!("then run `pes sync --force` to replace them with the generated files.");
    }

    if a.baseline {
        let project = load_project(&root, &app.bundle)?;
        println!("\nRunning every check, builds and tests included, to record what fails today...");
        let report = run(&app.env(), &project, &RunOptions { phase: Phase::Full, ..Default::default() })?;
        let entries = baseline_entries(&report.results, &today());
        if entries.is_empty() {
            println!("\nNo failing checks at adoption: no baseline needed.");
        } else {
            let file = root.join(PES_DIR).join("exceptions.toml");
            let existing = std::fs::read_to_string(&file).unwrap_or_default();
            std::fs::write(&file, existing + &entries.concat())?;
            println!("\nBaseline recorded for {} failing check(s). They show as EXEMPT; remove each entry as you fix it.", entries.len());
            println!("Each entry has a ceiling (`max`): a new finding fails, a fixed one is dropped with `pes ratchet`.");
            println!(
                "Command checks (tests, audits) are counted as one finding: a different failure of the same command is not told apart."
            );
        }
    }
    println!(
        "\nNext: pes validate{}",
        if a.baseline { "" } else { "   (add --baseline on adopt to track existing failures as exceptions)" }
    );
    Ok(0)
}

/// One exception per failing check, limited to the files that fail today.
fn baseline_entries(results: &[CheckResult], date: &str) -> Vec<String> {
    let quoted = |value: &str| toml::Value::String(value.to_string()).to_string();
    let failed = results.iter().filter(|r| r.status == Status::Failed);
    failed
        .map(|r| {
            let files: Option<BTreeSet<String>> =
                r.findings.iter().map(|f| f.location.as_deref().map(|l| globset::escape(l.split(':').next().unwrap_or(l)))).collect();
            let paths = files.map_or_else(String::new, |files| {
                let list: Vec<String> = files.iter().map(|f| quoted(f)).collect();
                format!("paths = [{}]\n", list.join(", "))
            });
            format!(
                "\n[[exception]]\nstandard = {}\ncheck = {}\n{paths}reason = \"baseline: pre-existing at adoption\"\ndate = {}\nmax = {}\n",
                quoted(&r.standard),
                quoted(&r.check),
                quoted(date),
                r.findings.len()
            )
        })
        .collect()
}

/// Which folder plays the role of `src/` for each detected ecosystem, plus what to tell the user.
fn code_folders(files: &[String], detected: &[(String, String)]) -> (BTreeMap<String, String>, Vec<String>) {
    let mut sources = BTreeMap::new();
    let mut notes = Vec::new();
    for (plugin, dir) in detected {
        let extension = match plugin.as_str() {
            "python" => ".py",
            "dotnet" => ".cs",
            "rust" => ".rs",
            "go" => ".go",
            _ => ".ts",
        };
        let prefix = if dir == "." { String::new() } else { format!("{dir}/") };
        let mut folders: BTreeMap<&str, usize> = BTreeMap::new();
        let mut outside_tests = 0;
        for file in files.iter().filter_map(|f| f.strip_prefix(&prefix)).filter(|f| f.ends_with(extension)) {
            let folder = file.split_once('/').map_or(".", |(first, _)| first);
            if !matches!(folder, "tests" | "test") {
                outside_tests += 1;
                *folders.entry(folder).or_default() += 1;
            }
        }
        let in_src = folders.get("src").copied().unwrap_or(0);
        let main = folders.iter().filter(|(name, _)| **name != ".").max_by_key(|(_, count)| **count);
        let mut read = "src";
        if in_src == 0 {
            if let Some((name, _)) = main.filter(|(_, count)| **count * 2 > outside_tests) {
                sources.insert(plugin.clone(), (*name).to_string());
                read = name;
            }
        }
        let unread = outside_tests - folders.get(read).copied().unwrap_or(0);
        if read != "src" {
            notes.push(format!("{plugin}: code rules read `{prefix}{read}/` instead of `src/` (`source` in .pes/pes.toml)."));
        }
        if unread > 0 {
            notes.push(format!("{plugin}: {unread} {extension} file(s) outside `{prefix}{read}/` are NOT checked by the code rules."));
        }
    }
    (sources, notes)
}

#[cfg(test)]
mod tests {
    use super::code_folders;

    fn files(list: &[&str]) -> Vec<String> {
        list.iter().map(|f| (*f).to_string()).collect()
    }

    #[test]
    fn a_package_folder_stands_in_for_src_and_the_rest_is_reported() {
        let detected = [("python".to_string(), ".".to_string())];
        let (sources, notes) = code_folders(&files(&["app/a.py", "app/b.py", "tools/c.py", "tests/t.py"]), &detected);
        assert_eq!(sources["python"], "app");
        assert!(notes.iter().any(|n| n.contains("1 .py file(s)")), "{notes:?}");
    }

    #[test]
    fn with_src_or_with_no_dominant_folder_nothing_moves() {
        let detected = [("dotnet".to_string(), ".".to_string())];
        assert!(code_folders(&files(&["src/Api/A.cs"]), &detected).0.is_empty());
        let (sources, notes) = code_folders(&files(&["Api/A.cs", "Domain/B.cs"]), &detected);
        assert!(sources.is_empty());
        assert!(notes[0].contains("2 .cs file(s)"), "{notes:?}");
    }
}
