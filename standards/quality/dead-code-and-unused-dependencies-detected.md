+++
id = "PES-QUAL-006"
name = "Dead code and unused dependencies detected"
category = "quality"
level = "recommended"
layer = "static"
summary = "Surface unused code, imports and dependencies automatically and remove them."
applies_to = ["*"]
version = "1.0.0"
tools = ["IDE0051", "IDE0005", "ESLint no-unused-vars"]
references = ["https://learn.microsoft.com/en-us/dotnet/fundamentals/code-analysis/style-rules/ide0051"]
+++
## Rationale
Dead code misleads readers, costs maintenance and keeps vulnerable dependencies in the tree. Version control remembers deleted code, so keeping it "just in case" has no benefit.

## Correct
```ts
import { Injectable } from "@angular/core"; // used below
@Injectable({ providedIn: "root" })
export class Clock { now() { return new Date(); } }
```

## Incorrect
```ts
import { Injectable, OnInit, Input } from "@angular/core"; // OnInit, Input unused
```

## Enforcement
- .NET: IDE0051 (unused private members) and IDE0005 (unnecessary usings) raised to warning, so QUAL-001 fails the build.
- TypeScript: ESLint `no-unused-vars` (or `@typescript-eslint/no-unused-vars`); tsconfig `noUnusedLocals`.
