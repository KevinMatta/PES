+++
id = "PES-CPLX-003"
name = "Parameter count limit"
category = "complexity"
level = "mandatory"
layer = "static"
summary = "Limit function parameters; group related ones into an object."
applies_to = ["*"]
version = "1.0.0"
tools = ["ESLint max-params"]
references = ["https://eslint.org/docs/latest/rules/max-params"]
exceptions = "Constructors receiving injected dependencies, and generated code, may exceed the limit with a stated reason."
+++
## Rationale
Long parameter lists are hard to call correctly, especially with several parameters of the same type. A named parameter object or record states intent and lets you add fields without breaking callers.

## Correct
```csharp
public record CreateUserRequest(string Name, string Email, string Role, bool Active);
public User Create(CreateUserRequest request) => ...;
```

## Incorrect
```csharp
public User Create(string name, string email, string role, bool active, bool notify, string? tenant, int quota) => ...;
```

## Enforcement
- TypeScript: ESLint `max-params` (e.g. 4) at error level.
- .NET: no stock analyzer; use records or parameter objects, and a PES check or review for long signatures.
