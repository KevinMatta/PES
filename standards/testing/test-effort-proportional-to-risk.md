+++
id = "PES-TEST-003"
name = "Test effort proportional to risk (pyramid)"
category = "testing"
level = "recommended"
layer = "instructions"
summary = "Spend test effort where failure is costly; favour fast tests at the base."
applies_to = ["*"]
version = "1.0.0"
tools = ["code review"]
+++
## Rationale
Many fast unit tests for rules, fewer integration tests at boundaries, and a handful of end-to-end tests for critical journeys give the best feedback per minute. Risk, not a ratio, decides: payment logic deserves more than a static page. Do not test framework behavior or trivial getters.

## Correct
```
Pricing rules: many unit tests. Repository: integration test against a real DB.
Checkout journey: one e2e test.
```

## Incorrect
```
100% of effort on e2e tests (slow, flaky), while pricing rules have none.
```

## Enforcement
Review and agent instructions; coverage and mutation testing (TEST-006, TEST-008) are optional signals.
