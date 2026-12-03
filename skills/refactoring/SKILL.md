---
name: refactoring
description: Use when restructuring code without changing behaviour - reducing complexity, nesting or function size, removing duplication, clarifying names, splitting files. Not for behaviour changes or bug fixes.
---

# Refactoring

A refactor changes structure, never behaviour. Safety comes from tests that pin behaviour before you start.

## Procedure
1. **State the goal and the stop condition**: what smell, which files, what "done" looks like (e.g. a check passes, a function drops below a limit). Without a stop condition, refactors sprawl.
2. **Pin behaviour.** Find the tests covering the code (`pes context "<task>"`). If coverage of the touched behaviour is thin, add characterization tests first: they assert what the code does today, bugs included. Run them green.
3. **Get the signal.** `pes validate --phase fast` shows violated complexity, size and nesting checks. The relevant standards: `PES-CPLX-001` (cyclomatic), `PES-CPLX-002` (nesting), `PES-CPLX-003` (parameters), `PES-CPLX-004` (function length), `PES-CLEAN-003` (file size). Use `pes standards show <ID>` for limits.
4. **Small, reversible steps.** One transformation at a time (extract function, rename, move, inline, replace conditional). Run tests after each. Never mix a refactor with a behaviour change in the same step; if you find a bug, note it and fix it separately with a regression test.
5. **Choose the transformation by the smell:**
   - deep nesting or long conditionals: `references/conditional-complexity.md`;
   - duplicated knowledge (same rule in two places): extract it; duplicated text with different reasons to change stays duplicated (`PES-SIMPLE-001`);
   - large class or file with several reasons to change: split by responsibility (`PES-SOLID-001`);
   - long parameter lists: parameter object or record (`PES-CPLX-003`);
   - unclear names: rename to the domain term (`PES-CLEAN-001`);
   - dead or commented-out code: delete it; version control remembers (`PES-CLEAN-006`, `PES-QUAL-006`).
6. **Do not add abstraction for its own sake.** Extract only when it removes a real smell; an interface with one implementation and no test seam is speculative (`PES-SIMPLE-003`).
7. **Public contracts stay stable** unless the task says otherwise. If a signature must change, update all callers in the same change.
8. **Review the diff**: it should read as moves and renames plus simplification. Anything that looks like new behaviour is out of scope.

## Judgment checks
- Is the result easier to explain in one sentence than before?
- Did I reduce the number of concepts a reader must hold, or just move them?
- Would a reviewer be able to verify "no behaviour change" from the diff and tests?

## Verify
- Tests green before, after every step, and at the end (same tests, none deleted or weakened).
- `pes validate --phase fast` shows the targeted violations gone and no new ones; `pes validate` before finishing.

## Report
Goal and stop condition, transformations applied, tests run (before/after), check results, any bug found but left for a separate fix.
