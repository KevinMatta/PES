+++
id = "PES-CLEAN-006"
name = "No commented-out code"
category = "clean-code"
level = "recommended"
layer = "static"
summary = "Delete dead code instead of commenting it out."
applies_to = ["*"]
version = "1.0.0"
tools = ["PES forbid_pattern", "code review"]
+++
## Rationale
Commented-out code rots, confuses readers about intent, and is never re-enabled in practice. Version control already preserves history.

## Correct
```ts
const total = subtotal + tax;
```

## Incorrect
```ts
// const total = subtotal + tax + legacyFee;
// if (useOldRounding) { total = Math.floor(total); }
const total = subtotal + tax;
```

## Enforcement
A PES `forbid_pattern` check on obvious code-shaped comment lines (for example a comment ending in `;` or `{`) can catch most cases; the rest is review. There is no stock analyzer rule dedicated to this.
