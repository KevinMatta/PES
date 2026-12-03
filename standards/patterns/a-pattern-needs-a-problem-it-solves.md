+++
id = "PES-PATT-001"
name = "A pattern needs a problem it solves"
category = "patterns"
level = "recommended"
layer = "instructions"
summary = "Apply a design pattern only to a concrete problem you can name."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
Patterns are solutions to recurring problems, not goals. Using one without the problem adds indirection and vocabulary for no benefit. Before introducing a pattern, state the problem in one sentence (for example, "payment providers vary and will be added") and check that a plain function would not do.

## Correct
```ts
// Problem: three tax regimes selected at runtime. A lookup of strategies is justified.
const taxFor: Record<Regime, (amount: number) => number> = { eu: vat, us: salesTax, none: () => 0 };
```

## Incorrect
```ts
class TaxCalculatorFactoryProvider { create(): TaxCalculatorFactory { ... } }  // one regime, no variation
```

## Enforcement
Review and agent instructions: the pull request or code comment should name the problem the pattern solves.
