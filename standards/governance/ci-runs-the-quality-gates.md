+++
id = "PES-GOV-004"
name = "CI runs the quality gates"
category = "governance"
level = "mandatory"
layer = "static"
summary = "Continuous integration runs the same build, test and validate gates on every change."
applies_to = ["*"]
version = "1.0.0"
tools = ["GitHub Actions", "pes validate"]
exceptions = "none"
+++
## Rationale
Local checks can be skipped; CI cannot. Running the gates on every push and pull request is what makes the other standards binding. CI uses the same commands developers and agents run locally.

## Correct
```yaml
on: [push, pull_request]
jobs:
  api:
    steps:
      - run: dotnet build -warnaserror && dotnet test
      - run: pes validate --phase full
```

## Incorrect
A workflow that runs on a manual trigger only, or with `continue-on-error: true` on test jobs.

## Enforcement
The core plugin checks that a CI workflow exists and invokes the gates. PES assembles `.github/workflows/ci.yml` from plugin job snippets.
