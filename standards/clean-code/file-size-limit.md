+++
id = "PES-CLEAN-003"
name = "File size limit (single responsibility per file)"
category = "clean-code"
level = "mandatory"
layer = "static"
summary = "Keep source files at or below 400 lines; split by responsibility."
applies_to = ["*"]
version = "1.0.0"
tools = ["PES max_lines check", "ESLint max-lines"]
references = ["https://eslint.org/docs/latest/rules/max-lines"]
exceptions = "Generated code, migrations and data fixtures are excluded by glob; hand-written files need an ADR or split."
+++
## Rationale
Very large files usually mix responsibilities, are hard to navigate and cause merge conflicts. A hard line limit is a cheap, objective proxy that forces the split conversation early. It is also what keeps agent context windows effective.

## Correct
```
orders/
  OrderService.cs        (180 lines)
  OrderPricing.cs        (120 lines)
  OrderValidator.cs      (90 lines)
```

## Incorrect
```
orders/OrderService.cs   (1,400 lines: pricing, validation, persistence, mapping)
```

## Enforcement
- All ecosystems: PES `max_lines` check (400) on source globs, excluding generated code.
- TypeScript: ESLint `max-lines` may mirror it in the editor.
