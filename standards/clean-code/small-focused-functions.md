+++
id = "PES-CLEAN-002"
name = "Small focused functions"
category = "clean-code"
level = "recommended"
layer = "static"
summary = "A function does one thing at one level of abstraction."
applies_to = ["*"]
version = "1.0.0"
tools = ["ESLint max-lines-per-function", "ESLint complexity", "Roslyn CA1502"]
+++
## Rationale
Small functions are easier to name, test and reuse, and their bugs are easier to see. Size is a symptom: the goal is one reason to change and one level of abstraction, not an arbitrary line count. Do not split a clear linear sequence only to hit a number.

## Correct
```ts
function checkout(cart: Cart): Receipt {
  const order = buildOrder(cart);
  const payment = charge(order);
  return issueReceipt(order, payment);
}
```

## Incorrect
```ts
function checkout(cart: Cart) {
  // 120 lines: validation, pricing, HTTP call, formatting, logging mixed together
}
```

## Enforcement
Measured indirectly through CPLX-001 (complexity) and CPLX-004 (function length). Focus and abstraction level are judged in review.
