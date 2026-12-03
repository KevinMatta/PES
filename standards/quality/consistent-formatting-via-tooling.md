+++
id = "PES-QUAL-003"
name = "Consistent formatting via tooling"
category = "quality"
level = "mandatory"
layer = "static"
summary = "Formatting is decided by a formatter and verified in CI, not by review."
applies_to = ["*"]
version = "1.0.0"
tools = [".editorconfig", "dotnet format", "Prettier"]
references = ["https://editorconfig.org", "https://prettier.io/docs/en/cli.html"]
exceptions = "none"
+++
## Rationale
Style debates and whitespace diffs waste review time and hide real changes. A single formatter configured in the repo gives one answer, and a check mode makes drift fail fast.

## Correct
```
.editorconfig            # indent, line endings, charset, C# style rules
.prettierrc              # TS/HTML/SCSS formatting
CI: dotnet format --verify-no-changes
CI: prettier --check .
```

## Incorrect
```
No .editorconfig; each developer uses personal IDE settings,
and formatting is fixed by hand in code review.
```

## Enforcement
- .NET: `.editorconfig` at repo root; `dotnet format --verify-no-changes` in CI.
- TypeScript: Prettier config plus `prettier --check`.
