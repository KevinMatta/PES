+++
id = "PES-TEST-010"
name = "Performance tests where a budget exists"
category = "testing"
level = "contextual"
layer = "test"
summary = "Automate performance checks only where a stated budget or SLO exists."
applies_to = ["*"]
version = "1.0.0"
tools = ["k6", "NBomber", "BenchmarkDotNet"]
+++
## Rationale
Performance tests without a target produce numbers nobody acts on. When a budget exists (p95 latency, throughput, bundle size), a test that enforces it catches regressions early. Measure first, in line with PERF-007.

## Correct
```js
export const options = { thresholds: { http_req_duration: ["p(95)<300"] } };  // k6
```

## Incorrect
```
Load test runs nightly, results are never compared with any target.
```

## Enforcement
k6 or NBomber thresholds, or BenchmarkDotNet for hot paths, run in a scheduled job against a stable environment.
