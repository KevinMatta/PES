+++
id = "PES-SIMPLE-001"
name = "DRY applies to knowledge, not text"
category = "simplicity"
level = "recommended"
layer = "instructions"
summary = "Deduplicate business knowledge; tolerate code that merely looks alike."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
DRY means every piece of knowledge (a rule, a constant, a mapping) has one authoritative home. Two code blocks that look similar but change for different reasons are not duplication, and merging them couples unrelated things. Wait for the third occurrence and confirm it is the same rule before extracting.

## Correct
```ts
export const MAX_RETRIES = 3;   // one rule, used by client and worker
```

## Incorrect
```ts
// Merged only because the lines look alike; shipping and tax rules now move together
function applyRule(kind: "ship" | "tax", x: number, flag?: boolean, mode?: string) { ... }
```

## Enforcement
Review and agent instructions. Copy-paste detectors may inform but must not gate.
