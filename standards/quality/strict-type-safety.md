+++
id = "PES-QUAL-002"
name = "Strict type safety"
category = "quality"
level = "mandatory"
layer = "static"
summary = "Enable the strictest type checking the language offers and do not bypass it."
applies_to = ["*"]
version = "1.0.0"
tools = ["C# Nullable", "tsconfig strict", "@typescript-eslint/no-explicit-any"]
references = ["https://learn.microsoft.com/en-us/dotnet/csharp/nullable-references", "https://www.typescriptlang.org/tsconfig#strict"]
exceptions = "Untyped third-party boundaries may use `unknown` plus narrowing; `any` or `!` need a comment with the reason."
+++
## Rationale
The compiler is the cheapest reviewer. Nullable reference types and TypeScript strict mode move whole classes of runtime errors (null dereference, implicit any) to compile time. Loosening them later is far costlier than starting strict.

## Correct
```xml
<Nullable>enable</Nullable>
```
```json
{ "compilerOptions": { "strict": true, "noImplicitAny": true } }
```
```ts
function parse(input: unknown): number {
  if (typeof input !== "number") throw new TypeError("number expected");
  return input;
}
```

## Incorrect
```csharp
string name = null!;          // suppresses the check without a reason
```
```ts
function parse(input: any) { return input.value; }
```

## Enforcement
- .NET: `<Nullable>enable</Nullable>` in `Directory.Build.props`, with QUAL-001 turning nullable warnings into errors.
- TypeScript: `strict: true` in tsconfig; ESLint `@typescript-eslint/no-explicit-any`.
