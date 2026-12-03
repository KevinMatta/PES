+++
id = "PES-PERF-006"
name = "Performance budgets defined and enforced"
category = "performance"
level = "mandatory"
layer = "static"
summary = "Define bundle-size budgets for frontends and make the build fail when exceeded."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["angular.json budgets"]
exceptions = "Backend services document their latency/throughput expectations in the README instead (recommended behaviour, not checked)."
+++
## Rationale
Bundles grow one dependency at a time. A budget makes growth a visible, deliberate decision instead of silent drift. Budgets are set from the project's real baseline, not guessed.

## Correct
```json
"budgets": [
  { "type": "initial", "maximumWarning": "500kB", "maximumError": "1MB" },
  { "type": "anyComponentStyle", "maximumWarning": "4kB", "maximumError": "8kB" }
]
```

## Incorrect
A production configuration in `angular.json` with no `budgets` entry.

## Enforcement
`file_contains` for `"budgets"` in `angular.json`; the production build (`ng build`) enforces the errors. Non-Angular frontends use their bundler's size limit tool.
