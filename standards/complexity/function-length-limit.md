+++
id = "PES-CPLX-004"
name = "Function length limit"
category = "complexity"
level = "recommended"
layer = "static"
summary = "Keep functions short enough to read without scrolling."
applies_to = ["*"]
version = "1.0.0"
tools = ["ESLint max-lines-per-function"]
references = ["https://eslint.org/docs/latest/rules/max-lines-per-function"]
+++
## Rationale
Length is a rough proxy for doing too much. A function that fits on one screen can be understood in one pass. Treat the limit as a prompt to look for a second responsibility, not as a reason to split a flat sequence arbitrarily.

## Correct
```ts
function register(req: Request) {
  const user = validate(req);
  save(user);
  notify(user);
}
```

## Incorrect
```ts
function register(req: Request) { /* 150 lines of validation, SQL and email formatting */ }
```

## Enforcement
- TypeScript: ESLint `max-lines-per-function` (e.g. 50, skipping blank lines and comments).
- .NET: no stock line-count analyzer; CA1502 complexity bounds it indirectly.
