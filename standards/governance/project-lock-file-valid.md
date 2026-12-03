+++
id = "PES-GOV-001"
name = "Project lock file valid (.pes/pes.toml)"
category = "governance"
level = "mandatory"
layer = "static"
summary = "The project's .pes/pes.toml exists, parses, and records the catalogue version, stacks and active standards."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes lock_valid check"]
exceptions = "none"
+++
## Rationale
The lock file pins which standards and plugin versions govern the project, so results are reproducible and upgrades are deliberate. A missing or corrupt lock means nobody knows what rules apply.

## Correct
`.pes/pes.toml` is committed, produced by `pes create`/`pes init`, and updated only through `pes` commands.

## Incorrect
Deleting `.pes/` to silence a failing check, or hand-editing versions in the lock.

## Enforcement
The core plugin's `lock_valid` check runs in `pes validate`.
