+++
id = "PES-SOLID-005"
name = "Dependency Inversion"
category = "solid"
level = "recommended"
layer = "design"
summary = "Business logic depends on abstractions it owns, not on infrastructure details."
applies_to = ["*"]
version = "1.0.0"
tools = ["ARCH-001 dependency rules", "code review"]
+++
## Rationale
Policy code that references databases, HTTP clients or frameworks directly cannot be tested or changed without dragging those along. Define the abstraction on the policy side and implement it at the edge. This is proportional: a small CRUD slice does not need an interface for every collaborator. Pairs with PES-ARCH-001.

## Correct
```csharp
public interface IPaymentGateway { Task<Receipt> ChargeAsync(Money amount); }  // in domain
public sealed class StripeGateway : IPaymentGateway { ... }                     // in infrastructure
```

## Incorrect
```csharp
public class Checkout { private readonly StripeClient _stripe = new("key"); }
```

## Enforcement
Enforced structurally through the dependency rules of PES-ARCH-001 (domain may not reference infrastructure); the choice of when an abstraction is worth it is a design review matter.
