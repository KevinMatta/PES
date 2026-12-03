+++
id = "PES-CPLX-005"
name = "Guard clauses and early returns"
category = "complexity"
level = "recommended"
layer = "static"
summary = "Handle invalid or trivial cases first and return early."
applies_to = ["*"]
version = "1.0.0"
tools = ["ESLint no-else-return"]
references = ["https://eslint.org/docs/latest/rules/no-else-return"]
+++
## Rationale
Guard clauses keep the main path unindented and make preconditions visible at the top. This does not forbid else: use it when both branches are genuinely symmetrical alternatives.

## Correct
```csharp
if (order is null) throw new ArgumentNullException(nameof(order));
if (order.Lines.Count == 0) return Money.Zero;
return order.Lines.Sum(l => l.Total);
```

## Incorrect
```csharp
if (order != null) {
    if (order.Lines.Count > 0) { return order.Lines.Sum(l => l.Total); }
    else { return Money.Zero; }
} else { throw new ArgumentNullException(nameof(order)); }
```

## Enforcement
- TypeScript: ESLint `no-else-return`.
- .NET: reviewed; CA1502 and CPLX-002 limit the worst nesting.
