+++
id = "PES-PATT-002"
name = "Non-trivial pattern choices recorded in an ADR"
category = "patterns"
level = "contextual"
layer = "instructions"
summary = "Record significant structural pattern decisions and their alternatives in an ADR."
applies_to = ["*"]
version = "1.0.0"
tools = ["ADR in docs/adr"]
+++
## Rationale
Choices such as CQRS, event sourcing, a mediator, or a plugin architecture shape the whole codebase and are expensive to reverse. A short ADR captures context, the alternatives considered and the trade-offs, so later readers can tell when the decision no longer holds. Local, easily reversible choices (a strategy in one class) do not need an ADR.

## Correct
```
docs/adr/0007-use-outbox-pattern-for-order-events.md
Context: events must not be lost if the broker is down.
Decision: transactional outbox. Alternatives: dual write, CDC.
```

## Incorrect
```
CQRS and a mediator are introduced across the codebase with no written reason.
```

## Enforcement
Applies when a change introduces a codebase-wide pattern. DOC-002 verifies that ADRs exist; whether a given decision needed one is a review judgment.
