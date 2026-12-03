+++
id = "PES-ARCH-003"
name = "Explicit module boundaries and public surface"
category = "architecture"
level = "recommended"
layer = "design"
summary = "Each module exposes a deliberate public API and hides the rest."
applies_to = ["*"]
version = "1.0.0"
tools = ["internal visibility", "index.ts barrels", "ESLint no-restricted-imports"]
+++
## Rationale
When anything can be imported from anywhere, every file is part of the API and refactoring becomes risky. A small public surface lets a module change internally without rippling outward. Scale this to the project: a small app can have a single module.

## Correct
```csharp
public sealed class OrdersModule { ... }      // public entry
internal sealed class OrderPricing { ... }    // hidden
```
```ts
// orders/index.ts exports only the public API
export { OrdersFacade } from "./orders.facade";
```

## Incorrect
```ts
import { priceLines } from "../orders/internal/pricing/helpers";  // deep import
```

## Enforcement
Use `internal` visibility in .NET; in TypeScript, barrel files plus ESLint `no-restricted-imports` patterns against deep imports. Complements ARCH-001.
