+++
id = "PES-PERF-005"
name = "Caching with explicit invalidation"
category = "performance"
level = "contextual"
layer = "design"
summary = "Add a cache only for measured need, with a defined expiry and invalidation rule."
applies_to = ["*"]
version = "1.0.0"
tools = ["IMemoryCache", "HybridCache"]
+++
## Rationale
Caches trade correctness for speed. Without a stated lifetime and invalidation trigger they serve stale data silently. Add one only after measuring a bottleneck (PERF-007), and document what keeps it correct.

## Correct
A cache entry with an absolute expiration, a key that includes every input that affects the value, and invalidation on the write path.

## Incorrect
A static dictionary used as a cache: unbounded, never invalidated, not thread-safe.

## Enforcement
Review; when a cache is added the ADR or code comment states expiry and invalidation.
