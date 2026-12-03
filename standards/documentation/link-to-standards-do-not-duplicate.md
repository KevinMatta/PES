+++
id = "PES-DOC-003"
name = "Do not duplicate standards; link to them"
category = "documentation"
level = "recommended"
layer = "instructions"
summary = "Reference standards by id instead of copying their text into project documents."
applies_to = ["*"]
version = "1.0.0"
tools = []
+++
## Rationale
Copied rules go stale and conflict with the source. The catalogue is the single source of truth; project docs say what is specific to the project and point to ids.

## Correct
"Error format follows PES-API-002; the only addition is the `traceId` extension."

## Incorrect
Pasting the full text of a standard into `AGENTS.md` or the README.

## Enforcement
Instructions and review; AI-002 keeps AGENTS.md compact.
