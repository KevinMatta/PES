+++
id = "PES-FE-002"
name = "Explicit state management, single source of truth"
category = "frontend"
level = "recommended"
layer = "design"
summary = "Each piece of state has one owner; derive the rest instead of copying it."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["Angular signals"]
+++
## Rationale
Duplicated state drifts out of sync. Use signals (or the project's chosen store) for state, `computed` for derived values, and keep the scale proportional: local component state needs no store.

## Correct
```ts
items = signal<Item[]>([]);
total = computed(() => this.items().reduce((s, i) => s + i.price, 0));
```

## Incorrect
```ts
items: Item[] = []; total = 0;   // total updated by hand in five places
```

## Enforcement
Review. Record the chosen state approach in an ADR when it goes beyond signals.
