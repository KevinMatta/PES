+++
id = "PES-QUAL-001"
name = "Warnings are errors"
category = "quality"
level = "mandatory"
layer = "static"
summary = "Treat compiler and linter warnings as build failures."
applies_to = ["*"]
version = "1.0.0"
tools = ["MSBuild TreatWarningsAsErrors", "tsc strict", "ESLint --max-warnings 0"]
references = ["https://learn.microsoft.com/en-us/dotnet/csharp/language-reference/compiler-options/errors-warnings", "https://eslint.org/docs/latest/use/command-line-interface"]
exceptions = "A single named warning may be downgraded in config with a comment stating the reason and a removal condition; never blanket-disable."
+++
## Rationale
Warnings that are tolerated accumulate until real problems hide among them. Failing the build on warnings keeps the signal clean and makes every new warning a decision, not noise. This applies equally to humans and agents.

## Correct
```xml
<PropertyGroup>
  <TreatWarningsAsErrors>true</TreatWarningsAsErrors>
</PropertyGroup>
```
```json
{ "scripts": { "lint": "eslint . --max-warnings 0" } }
```

## Incorrect
```xml
<TreatWarningsAsErrors>false</TreatWarningsAsErrors>
<NoWarn>$(NoWarn);CS8602;CS8618</NoWarn>
```
```ts
// eslint-disable-next-line  (no rule, no reason)
```

## Enforcement
- .NET: `TreatWarningsAsErrors` set to true in `Directory.Build.props`; `dotnet build` in CI.
- TypeScript: `eslint --max-warnings 0` and `tsc --noEmit` in CI.
