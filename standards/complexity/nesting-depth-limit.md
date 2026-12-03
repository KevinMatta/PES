+++
id = "PES-CPLX-002"
name = "Nesting depth limit"
category = "complexity"
level = "mandatory"
layer = "static"
summary = "Limit block nesting to a small fixed depth."
applies_to = ["*"]
version = "1.0.0"
tools = ["ESLint max-depth", "Roslyn CA1502"]
references = ["https://eslint.org/docs/latest/rules/max-depth"]
exceptions = "none"
+++
## Rationale
Deep nesting forces readers to hold many conditions in mind. Guard clauses, extraction and early returns flatten code without removing logic.

## Correct
```ts
for (const item of items) {
  if (!item.active) continue;
  process(item);
}
```

## Incorrect
```ts
for (const a of xs) { if (a) { for (const b of a.ys) { if (b) { if (b.ok) { run(b); } } } } }
```

## Enforcement
- TypeScript: ESLint `max-depth` (e.g. 3) at error level.
- .NET: there is no dedicated depth rule; nesting is bounded indirectly through CPLX-001 (CA1502), since each nested branch raises complexity.
