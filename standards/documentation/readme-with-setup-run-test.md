+++
id = "PES-DOC-001"
name = "README with setup, run and test"
category = "documentation"
level = "mandatory"
layer = "static"
summary = "Every project and stack has a README explaining how to set up, run and test it."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes docs_baseline check"]
exceptions = "none"
+++
## Rationale
A newcomer or an agent must be able to start the project from the README alone. The README stays short and accurate, and commands in it are the same ones CI runs.

## Correct
```markdown
# Orders API
## Setup
dotnet restore
## Run
dotnet run --project src/Api
## Test
dotnet test
```

## Incorrect
An empty README, or one describing commands that no longer work.

## Enforcement
The core plugin's `docs_baseline` check verifies the README exists with setup, run and test sections.
