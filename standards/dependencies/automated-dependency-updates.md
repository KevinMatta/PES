+++
id = "PES-DEP-004"
name = "Automated dependency update configuration"
category = "dependencies"
level = "recommended"
layer = "static"
summary = "Configure Dependabot or Renovate so updates arrive as small, tested pull requests."
applies_to = ["*"]
version = "1.0.0"
tools = ["Dependabot", "Renovate"]
+++
## Rationale
Small, frequent updates are far cheaper than a yearly big-bang upgrade, and they close security fixes quickly. The CI gates decide whether an update is safe.

## Correct
```yaml
# .github/dependabot.yml
version: 2
updates:
  - package-ecosystem: "nuget"
    directory: "/"
    schedule: { interval: "weekly" }
  - package-ecosystem: "github-actions"
    directory: "/"
    schedule: { interval: "weekly" }
```

## Incorrect
No update tool, with versions untouched for years.

## Enforcement
`file_exists` for `.github/dependabot.yml` (or `renovate.json`) in the project plugin.
