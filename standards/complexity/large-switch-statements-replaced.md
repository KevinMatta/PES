+++
id = "PES-CPLX-006"
name = "Large switch statements replaced by lookup/strategy/pattern matching"
category = "complexity"
level = "recommended"
layer = "design"
summary = "Replace growing switch or if-chains with a lookup table, strategy or pattern matching."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review", "ESLint complexity"]
+++
## Rationale
A switch that grows with every new variant is a change magnet. A map or switch expression keeps the mapping declarative; a strategy fits when each case carries behavior. A short, stable switch is fine; this targets large or ever-growing ones.

## Correct
```ts
const rates: Record<Zone, number> = { eu: 4, us: 6, asia: 9 };
const cost = rates[zone];
```
```csharp
var label = status switch { Status.Open => "Open", Status.Closed => "Closed", _ => "Unknown" };
```

## Incorrect
```ts
switch (kind) { case "a": /* 15 lines */ break; case "b": /* 15 lines */ break; /* 12 more cases */ }
```

## Enforcement
Review, backed by the complexity limit of CPLX-001, which fails when a switch grows past the threshold.
