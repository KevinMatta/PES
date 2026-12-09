+++
id = "PES-DOC-007"
name = "No comments in product code"
category = "documentation"
level = "mandatory"
layer = "static"
summary = "Do not write comments in source; only `why:` notes about external constraints."
applies_to = ["react", "angular", "dotnet"]
version = "1.0.0"
tools = ["ESLint", "pes validate (C# parser)"]
exceptions = "none"
+++
## Rationale
Comments go stale, cannot fail a build and let an agent justify a workaround. Names, types, tests and lint messages carry the intent.

## Correct
```ts
// why: the gateway rejects amounts under 50 cents
const charged = Math.max(amount, MINIMUM_CHARGE);
```

## Incorrect
```ts
// temporary hack, keep this timeout
setTimeout(retry, 500);
```

## Enforcement
React and Angular: ESLint `pes/no-comments` with inline disables ignored.
.NET: `pes validate` parses `src/**/*.cs` and rejects every comment, XML documentation included.
