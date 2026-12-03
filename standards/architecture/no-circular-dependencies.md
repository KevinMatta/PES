+++
id = "PES-ARCH-006"
name = "No circular dependencies"
category = "architecture"
level = "mandatory"
layer = "static"
summary = "Modules and files must not depend on each other in a cycle."
applies_to = ["*"]
version = "1.0.0"
tools = ["eslint-plugin-import import/no-cycle", "madge"]
references = ["https://github.com/import-js/eslint-plugin-import/blob/main/docs/rules/no-cycle.md"]
exceptions = "none"
+++
## Rationale
Cycles make modules impossible to understand, test or change in isolation, and cause initialization-order bugs. Break them by extracting the shared piece or inverting one dependency.

## Correct
```
orders -> shared
billing -> shared
billing -> orders
```

## Incorrect
```ts
// orders.ts: import { invoice } from "./billing";
// billing.ts: import { order } from "./orders";   // cycle
```

## Enforcement
- TypeScript: ESLint `import/no-cycle` (eslint-plugin-import) or `madge --circular` in CI.
- .NET: project references cannot form a cycle (MSBuild rejects them), so only namespace-level cycles inside a project remain; keep those in check with ARCH-001 tests.
