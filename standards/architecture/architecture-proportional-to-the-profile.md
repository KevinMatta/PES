+++
id = "PES-ARCH-004"
name = "Architecture proportional to the profile; deviations recorded"
category = "architecture"
level = "mandatory"
layer = "instructions"
summary = "Use the structure the project profile calls for, and record any departure in an ADR."
applies_to = ["*"]
version = "1.0.0"
tools = ["ADR review"]
exceptions = "none"
manual_review_reason = "Whether a structure fits the project's size and risk is a judgment; reviewers compare the code layout with the chosen profile and its ADRs."
+++
## Rationale
A simple API does not need Clean Architecture, and a complex domain does not fit a single folder of handlers. The profile chosen at project creation sets the expected structure. Adding layers beyond it, or collapsing them below it, is allowed only when the reason is written down, so the decision can be revisited.

## Correct
```
profile: minimal-api   -> feature folders, no repository layer
docs/adr/0003-introduce-domain-layer.md   # records why the profile was outgrown
```

## Incorrect
```
Minimal CRUD service with Domain/Application/Infrastructure/Contracts projects
and per-entity repositories, with no ADR explaining the need.
```

## Enforcement
No executable check. Reviewers (human or agent) compare the layout with the profile in `.pes/pes.toml` and require an ADR for any deviation.
