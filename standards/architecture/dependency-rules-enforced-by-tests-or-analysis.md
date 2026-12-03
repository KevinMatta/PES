+++
id = "PES-ARCH-001"
name = "Dependency rules enforced by tests/analysis"
category = "architecture"
level = "mandatory"
layer = "test"
summary = "Encode allowed dependency directions as automated checks, not documentation."
applies_to = ["*"]
version = "1.0.0"
tools = ["NetArchTest", "ArchUnitNET", "ESLint no-restricted-imports", "PES forbid_pattern"]
references = ["https://eslint.org/docs/latest/rules/no-restricted-imports"]
exceptions = "Single-project applications with no layering may declare the rules trivially; rules still need to exist once a second module appears."
+++
## Rationale
Layering rules that live only in a diagram erode quietly. A failing test or lint turns the rule into a constraint that agents and humans cannot violate by accident. Rules should match the chosen architecture (see ARCH-004), not impose one.

## Correct
```csharp
[Fact]
public void Domain_does_not_depend_on_infrastructure() =>
    Types.InAssembly(typeof(Order).Assembly)
         .ShouldNot().HaveDependencyOn("MyApp.Infrastructure")
         .GetResult().IsSuccessful.Should().BeTrue();
```
```js
// eslint.config.js
"no-restricted-imports": ["error", { patterns: ["**/infrastructure/**"] }]  // in domain/
```

## Incorrect
```ts
// domain/order.ts
import { HttpClient } from "../infrastructure/http-client";
```

## Enforcement
- .NET: architecture tests (NetArchTest or ArchUnitNET) run with `dotnet test`; or PES `forbid_pattern` on `using` directives.
- Angular/TypeScript: ESLint `no-restricted-imports` (per-folder overrides) or PES `forbid_pattern` on import paths.
