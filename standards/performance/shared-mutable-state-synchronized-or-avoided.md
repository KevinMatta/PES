+++
id = "PES-PERF-011"
name = "Shared mutable state is synchronized or avoided"
category = "performance"
level = "recommended"
layer = "instructions"
summary = "Avoid shared mutable state; when unavoidable, use thread-safe types or explicit locking."
applies_to = ["*"]
version = "1.0.0"
tools = []
+++
## Rationale
Race conditions are intermittent and expensive to debug. Services registered as singletons are shared by all requests, so any mutable field in them is shared state.

## Correct
```csharp
private readonly ConcurrentDictionary<string, int> _counts = new();
_counts.AddOrUpdate(key, 1, (_, n) => n + 1);
```
Prefer immutable records and per-request (scoped) state.

## Incorrect
```csharp
private static readonly Dictionary<string, int> Counts = new();   // mutated from many requests
```

## Enforcement
Instructions and review; concurrency tests for code that must share state.
