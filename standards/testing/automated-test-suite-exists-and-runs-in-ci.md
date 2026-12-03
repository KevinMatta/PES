+++
id = "PES-TEST-001"
name = "Automated test suite exists and runs in CI"
category = "testing"
level = "mandatory"
layer = "test"
summary = "Every project has an automated test suite that CI runs on each change."
applies_to = ["*"]
version = "1.0.0"
tools = ["dotnet test", "npm test", "CI workflow"]
exceptions = "none"
+++
## Rationale
Tests that are not run automatically stop being run. A suite wired into CI gives every change, from a person or an agent, the same independent verification.

## Correct
```yaml
- run: dotnet test --no-build
- run: npm test -- --watch=false
```

## Incorrect
```
Tests exist in the repo but CI only builds; or no test project exists.
```

## Enforcement
- .NET: a test project exists; the CI job runs `dotnet test`.
- TypeScript: a `test` script exists and CI runs it non-interactively.
