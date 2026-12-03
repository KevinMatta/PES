+++
id = "PES-CPLX-007"
name = "Complex boolean expressions named/extracted"
category = "complexity"
level = "recommended"
layer = "instructions"
summary = "Give multi-part conditions a name that states the business rule."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
A condition with several operators makes the reader decode logic before understanding intent. A well-named variable or function documents the rule and can be tested on its own.

## Correct
```ts
const isEligibleForRefund = order.isPaid && !order.isShipped && daysSince(order.date) <= 30;
if (isEligibleForRefund) refund(order);
```

## Incorrect
```ts
if (order.isPaid && !order.isShipped && (Date.now() - order.date) / 864e5 <= 30 || user.isAdmin && !order.locked) refund(order);
```

## Enforcement
Review and agent instructions; CA1502 and ESLint `complexity` count boolean operators and catch the extreme cases.
