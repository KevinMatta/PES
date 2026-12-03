+++
id = "PES-GOV-003"
name = "Agent instructions in sync with canonical source"
category = "governance"
level = "mandatory"
layer = "static"
summary = "Generated agent instruction files match the canonical source; edit the source and regenerate."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes instructions_sync check"]
exceptions = "none"
+++
## Rationale
Different agents read different files (`AGENTS.md`, tool-specific variants). Hand-edits to generated files diverge and make agents behave differently on the same project. One canonical source feeds all (see AI-005).

## Correct
Change the canonical instructions, then run the PES sync command so every generated file updates.

## Incorrect
Editing `AGENTS.md` directly and leaving the other agent files stale.

## Enforcement
The core plugin's `instructions_sync` check fails when generated files differ from the source.
