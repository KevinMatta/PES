+++
id = "PES-GOV-005"
name = "Work type determines the flow"
category = "governance"
level = "contextual"
layer = "instructions"
summary = "Pick the workflow by work type: a spec for features, reproduction first for bugs, small steps for refactors."
applies_to = ["*"]
version = "1.0.0"
tools = []
+++
## Rationale
Process proportional to the work avoids both bureaucracy and chaos. A feature needs a short spec and acceptance criteria; a bug needs a failing test first (TEST-004); a refactor must not change behavior; a chore needs only the gates.

## Correct
"New export feature: write the spec, agree acceptance criteria, then implement." "Bug: reproduce with a failing test, fix, keep the test."

## Incorrect
Starting a large feature without any written intent, or demanding a full spec for a typo fix.

## Enforcement
Instructions in AGENTS.md and review; no automated check.
