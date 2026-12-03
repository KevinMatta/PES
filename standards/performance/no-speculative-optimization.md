+++
id = "PES-PERF-007"
name = "No speculative optimization; measure first"
category = "performance"
level = "recommended"
layer = "instructions"
summary = "Optimize only after a measurement shows a problem against a stated target."
applies_to = ["*"]
version = "1.0.0"
tools = []
+++
## Rationale
Premature optimization adds complexity, hides bugs and rarely hits the real bottleneck. Correct, simple code first; measure; change the proven hot spot; measure again.

## Correct
A change that cites a profile, benchmark or production metric before and after, and keeps the simple version when the gain is small.

## Incorrect
Hand-rolled caches, pooling or unsafe code added "because it should be faster" without a measurement.

## Enforcement
Instructions and review. Complements SIMPLE-003 (YAGNI) and PERF-010 budgets where a target exists.
