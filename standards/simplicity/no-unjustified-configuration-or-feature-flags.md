+++
id = "PES-SIMPLE-004"
name = "No unjustified configuration or feature flags"
category = "simplicity"
level = "contextual"
layer = "instructions"
summary = "Add settings and flags only for a named need, and give flags an owner and removal date."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
Each option multiplies the states to test and document. Make something configurable when operators genuinely must vary it per environment; otherwise keep a constant. Feature flags are valid for gradual rollout or kill switches but must be removed once the decision is made.

## Correct
```json
{ "PaymentTimeoutSeconds": 30 }
```
```ts
// flag: checkout-v2, owner: payments, remove after 2026-03-01
```

## Incorrect
```json
{ "UseNewLogic": true, "EnableOptimizedPath": false, "LegacyMode2": null }
```

## Enforcement
Review and agent instructions. Applies when a change adds configuration keys or flags.
