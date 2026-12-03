+++
id = "PES-DOC-006"
name = "Comments explain why, never what; rules live in lint messages"
category = "documentation"
level = "recommended"
layer = "instructions"
summary = "Comment the reason behind non-obvious code; encode rules as checks with clear messages, not prose."
applies_to = ["*"]
version = "1.0.0"
tools = []
+++
## Rationale
Good names explain what code does; comments carry intent, constraints and trade-offs. Rules that can be checked belong in lint or check messages, where they are enforced and cannot rot (see AI-003).

## Correct
```csharp
// The gateway rejects amounts below 50 cents, so round up before sending.
```

## Incorrect
```csharp
// increment i by one
i++;
```

## Enforcement
Review; CLEAN-006 forbids commented-out code.
