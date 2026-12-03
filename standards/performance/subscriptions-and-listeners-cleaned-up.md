+++
id = "PES-PERF-009"
name = "Subscriptions and listeners cleaned up"
category = "performance"
level = "recommended"
layer = "static"
summary = "Every subscription or event listener has a defined end tied to the owner's lifecycle."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["takeUntilDestroyed", "async pipe", "@typescript-eslint/no-floating-promises"]
references = ["https://angular.dev/best-practices/runtime-performance"]
+++
## Rationale
Forgotten subscriptions leak memory and keep running handlers on destroyed components. Prefer the `async` pipe, signals, or `takeUntilDestroyed` over manual unsubscribe.

## Correct
```ts
constructor() {
  this.store.items$.pipe(takeUntilDestroyed()).subscribe(items => this.items.set(items));
}
```

## Incorrect
```ts
ngOnInit() { interval(1000).subscribe(() => this.tick()); }   // never unsubscribed
```

## Enforcement
ESLint with typed rules (such as `@typescript-eslint/no-floating-promises`) and `forbid_pattern` for bare `.subscribe(` in components where configured; otherwise review.
