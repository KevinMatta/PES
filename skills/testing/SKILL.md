---
name: testing
description: Use when adding, fixing or reviewing tests - deciding what to test and at which level, writing regression tests for bugs, removing flaky or tautological tests, or reasoning about coverage.
---

# Testing

Tests are the executable form of the acceptance criteria. Effort is proportional to risk, not to line count (`pes standards show PES-TEST-003`). See `references/test-strategy-by-risk.md`.

## Procedure
1. **Find what exists.** `pes context "<task>"` for affected tests; read how neighbouring tests are structured, named and set up. Follow that style.
2. **Pick behaviours, not methods.** List the behaviours that matter (from the spec's acceptance criteria and test scenarios), then for each one its unfavourable cases (`PES-TEST-011`): empty or blank input, the last accepted and first rejected value, bad outside data, not found, not authorised, duplicate, dependency failure, cancellation, and what the user keeps after a failure. Test through the public surface.
3. **Choose the cheapest level that can catch the failure:**
   - unit: pure logic, branching rules, calculations;
   - integration: persistence, HTTP pipeline, serialization, wiring;
   - contract: API consumers and providers (`PES-TEST-005`);
   - end to end: only critical user journeys (`PES-TEST-009`).
4. **Bug fixes: write the failing test first.** Reproduce the bug as a test, watch it fail for the right reason, fix, watch it pass. A fix without a regression test is incomplete (`PES-TEST-004`).
5. **Write meaningful assertions.** Each test asserts an observable outcome; no empty or always-true tests (`PES-TEST-002`). Arrange-Act-Assert, one reason to fail, a name that states the behaviour.
6. **Keep tests deterministic** (`PES-TEST-007`): inject clocks, fake timers, seeded randomness, no real network, no sleeps for synchronization, no order dependence, isolated state.
7. **Test doubles with care.** Fake or stub at the boundary you own; do not mock what you are testing; avoid asserting on internal calls when output or state can be asserted.
8. **Check that tests can fail.** Temporarily break the code (or use mutation testing for critical logic, `PES-TEST-008`) and confirm a test goes red.
9. **Coverage is a signal, not a goal.** Floors are set per profile (`PES-TEST-006`); use uncovered lines to find missed scenarios, not to pad numbers.

## Judgment checks
- If the implementation were rewritten with the same behaviour, would this test still pass?
- Does a failure message tell the reader what broke?
- Is this test slow or flaky enough to be ignored soon?

## Verify
- Run the specific tests, then the full suite, then `pes validate --phase fast` (static test checks) and `pes validate`.
- For a regression test, show the red run before the fix and the green run after.

## Report
Tests added or changed (names), level chosen and why, red/green evidence for bug fixes, full-suite and `pes validate` output.
