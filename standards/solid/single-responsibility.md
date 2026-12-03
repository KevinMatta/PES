+++
id = "PES-SOLID-001"
name = "Single Responsibility"
category = "solid"
level = "recommended"
layer = "design"
summary = "A module has one reason to change."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review", "Roslyn CA1506"]
+++
## Rationale
When one class serves several actors (pricing rules, persistence, notification), a change for one risks the others. Group code by the reason it changes, not by technical layer for its own sake. Do not split prematurely: a small class with two closely related duties is fine until a second reason to change appears.

## Correct
```csharp
public sealed class InvoiceCalculator { public Money Total(Invoice i) => ...; }
public sealed class InvoiceEmailer { public Task SendAsync(Invoice i) => ...; }
```

## Incorrect
```csharp
public class Invoice { Money Total() {...} void SaveToSql() {...} void SendEmail() {...} }
```

## Enforcement
Design review. Size and coupling metrics (CLEAN-003, CA1506 class coupling) act as warning signs, not proof.
