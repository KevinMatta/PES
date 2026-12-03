+++
id = "PES-CLEAN-007"
name = "Predictable behavior: no hidden side effects"
category = "clean-code"
level = "contextual"
layer = "instructions"
summary = "A function's name and signature should reveal what it changes."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
Queries that mutate state, getters that call the network, and functions that modify their arguments surprise callers and cause order-dependent bugs. Separate reading from writing, and name side effects explicitly. Apply where state is shared across callers; local mutation inside a function is fine.

## Correct
```ts
function withDiscount(order: Order, pct: number): Order {
  return { ...order, total: order.total * (1 - pct) };
}
```

## Incorrect
```ts
function getTotal(order: Order): number {
  order.lastViewed = new Date();   // a "get" that writes
  return order.total;
}
```

## Enforcement
Review and agent instructions. Language features help: `readonly`, records and immutable types make accidental mutation a compile error.
