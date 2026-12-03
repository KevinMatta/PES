+++
id = "PES-CLEAN-001"
name = "Meaningful names"
category = "clean-code"
level = "recommended"
layer = "instructions"
summary = "Name things by intent and domain meaning, using the language's conventions."
applies_to = ["*"]
version = "1.0.0"
tools = [".editorconfig naming rules", "@typescript-eslint/naming-convention"]
+++
## Rationale
Code is read far more often than written. A name that states intent removes the need for a comment and makes wrong code look wrong. Domain vocabulary keeps code and conversations aligned.

## Correct
```csharp
decimal CalculateOverdueFee(Invoice invoice, DateOnly today) { ... }
```

## Incorrect
```csharp
decimal Calc(Invoice i, DateOnly d) { ... }   // what is calculated? what is d?
```

## Enforcement
Casing and prefix rules via `.editorconfig` naming rules (.NET) and `@typescript-eslint/naming-convention` (TypeScript). Intent and domain accuracy cannot be linted and are checked in review.
