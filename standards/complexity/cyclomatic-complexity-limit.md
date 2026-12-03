+++
id = "PES-CPLX-001"
name = "Cyclomatic complexity limit"
category = "complexity"
level = "mandatory"
layer = "static"
summary = "Keep cyclomatic complexity of each function within the configured limit."
applies_to = ["*"]
version = "1.0.0"
tools = ["Roslyn CA1502", "ESLint complexity"]
references = ["https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/quality-rules/ca1502", "https://eslint.org/docs/latest/rules/complexity"]
exceptions = "Exhaustive mappings (e.g. a flat switch over an enum) may be suppressed locally with a stated reason."
+++
## Rationale
Each branch adds a path that needs understanding and a test. High complexity correlates with defects and with code that agents and humans edit incorrectly. This is a limit on branching, not a ban on if/else: simple conditionals are fine.

## Correct
```ts
function shippingCost(o: Order): number {
  if (o.isDigital) return 0;
  return o.weightKg * ratePerKg(o.zone);
}
```

## Incorrect
```ts
function process(o: Order) {
  if (a) { if (b) { for (...) { if (c || d) { switch (e) { /* 20 more branches */ } } } } }
}
```

## Enforcement
- .NET: CA1502 (avoid excessive complexity) enabled with a threshold in `CodeMetricsConfig.txt`, severity raised so QUAL-001 fails the build.
- TypeScript: ESLint `complexity` with `max` set (e.g. 10), at error level.
