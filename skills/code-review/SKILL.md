---
name: code-review
description: Use when reviewing a diff, branch or pull request (yours or someone else's) for correctness, risk and maintainability. Focus on what tools cannot catch; let checks handle style and mechanical rules.
---

# Code review

A review spends human judgment on what machines cannot judge. Run the machines first; do not comment on anything a check already enforces.

## Procedure
1. **Run checks first.** `pes validate` on the branch. Failing checks are blocking findings; do not duplicate them with prose comments.
2. **Understand intent.** Read the spec, issue or PR description. If none exists for a feature, say so (`pes spec feature "<title>"`). Review against the intent, not your own preferences.
3. **Read the diff in this order:** tests (what behaviour is claimed), public contracts (API, schema, types), then logic, then the rest. Use `pes context "<task>"` to find callers and affected tests outside the diff.
4. **Hunt risk, in priority order:**
   1. Correctness: edge cases, off-by-one, null/empty, concurrency, error paths, partial failure, idempotency.
   2. Security: untrusted input, authz, secrets, injection (see `security-audit`).
   3. Data: migrations backward-compatible, transactions, irreversible changes (`database-engineering`).
   4. Compatibility: breaking changes to consumers of an API or type.
   5. Tests: do they assert behaviour, would they fail if the code were wrong? A bug fix needs a regression test (`pes standards show PES-TEST-004`).
   6. Design: new abstraction without a problem, logic in the wrong layer, boundary violations.
   7. Readability: names, hidden side effects, explanation-worthy complexity (`refactoring`).
5. **Check scope.** Flag unrelated changes, dead code, commented-out code, new dependencies without justification.
6. **Write findings** so they are actionable:
   - label severity: `blocker` (must fix), `should` (fix unless justified), `nit` (optional);
   - say what is wrong, why it matters, and a concrete fix or question;
   - one finding per point; cite `file:line`;
   - if a finding repeats across reviews, propose a check (`pes learn "<problem>"`, see `continuous-improvement`) instead of commenting again.
7. **Say what was good** only when it informs the author (a pattern worth copying).

## Judgment checks
- Would I be comfortable being paged for this change at 3 a.m.?
- What is the worst input this code could receive? What happens?
- If this is wrong, how quickly would we know (test, log, metric)?

## Verify
Re-run `pes validate` and the relevant tests after fixes land. Do not approve on reading alone when behaviour changed: run the tests or reproduce.

## Report
Verdict (approve / changes requested), findings grouped by severity with `file:line`, commands run with results, what you did not review (and why).
