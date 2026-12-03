# Test strategy by risk

Score the change on impact (what breaks if wrong) and likelihood (complexity, novelty, churn). Spend effort where both are high.

| Risk | Typical code | Strategy |
|---|---|---|
| High | Money, auth, permissions, data migrations, concurrency, public API contracts, parsing untrusted input | Unit tests for every rule and edge, integration tests on the real persistence/HTTP path, contract tests, consider mutation testing (`PES-TEST-008`), negative and abuse cases |
| Medium | Business workflows, validation, mapping with logic | Unit tests for branches, one integration test per workflow, error paths |
| Low | Thin glue, DTO mapping without logic, config wiring | Covered indirectly by integration tests; do not write per-line tests |
| UI | Components and flows | Component tests for logic and states; end-to-end only for critical journeys (`PES-TEST-009`); visual check by running the app |

## Shape
Many fast unit tests, fewer integration tests, very few end-to-end tests. If most defects escape only at integration, add integration tests, not more unit tests. Do not push everything to end-to-end: slow and flaky.

## Scenarios to enumerate before writing
- Happy path; each documented alternative path.
- Boundaries: empty, one, many, maximum, off-by-one, null/missing.
- Invalid and hostile input.
- Failure of each dependency (timeout, error, partial result).
- Concurrency or repeated delivery when state is shared (idempotency).
- Permissions: allowed, denied, other tenant or user.
- Time: time zones, DST, expiry boundaries (use an injected clock).

## Test data
Build minimal data per test with builders or factories; avoid shared mutable fixtures; no dependence on production data or execution order.

## When a test is not worth it
It would only restate the implementation, the code has no logic, or the framework already guarantees the behaviour. Say so in the report instead of adding noise.

## Flaky tests
Quarantine is not a fix. Find the nondeterminism (time, order, shared state, network, async waits) and remove it (`PES-TEST-007`).

Performance budgets, where one exists, get a test (`PES-TEST-010`).
