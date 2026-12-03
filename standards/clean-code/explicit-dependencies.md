+++
id = "PES-CLEAN-004"
name = "Explicit dependencies (no service locator, no hidden global state)"
category = "clean-code"
level = "recommended"
layer = "design"
summary = "Declare what a unit needs in its constructor or parameters."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review", "ESLint no-restricted-globals"]
+++
## Rationale
Hidden dependencies (service locators, static singletons, ambient globals) make behavior unpredictable and tests awkward. Explicit dependencies document coupling and let tests substitute collaborators without patching.

## Correct
```csharp
public sealed class InvoiceService(IClock clock, IInvoiceStore store) { ... }
```

## Incorrect
```csharp
public class InvoiceService {
  public void Close() => ServiceLocator.Get<IInvoiceStore>().Save(DateTime.Now);
}
```

## Enforcement
Mainly review. Banned locator or global-state APIs can be added to a project's `forbid_pattern` or `no-restricted-globals` config once identified.
