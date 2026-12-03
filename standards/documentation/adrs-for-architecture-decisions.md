+++
id = "PES-DOC-002"
name = "ADRs for architecture decisions"
category = "documentation"
level = "mandatory"
layer = "static"
summary = "Record significant architecture decisions as short ADRs under docs/adr."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes docs_baseline check"]
exceptions = "none"
+++
## Rationale
Code shows what was built, not why. An ADR captures context, decision and consequences, so people and agents do not reopen settled questions or undo them unknowingly. Keep them short; one decision per file.

## Correct
```markdown
# 0003 Use modular monolith
Status: accepted
Context: one team, one deployable, clear domains.
Decision: modules with explicit public surfaces in one process.
Consequences: simpler operations; boundaries enforced by tests.
```

## Incorrect
Choosing a message broker and leaving the reasoning in a chat thread.

## Enforcement
The core plugin's `docs_baseline` check verifies `docs/adr/` exists with at least one record. Whether a decision deserves an ADR is judged in review.
