---
name: spec-driven-development
description: Use at the start of any non-trivial work to pick the flow for its type (feature, bug, refactor, architecture improvement, migration, technical debt) and write a concise spec with the right validation steps.
---

# Spec-driven development

A spec is a short, testable agreement, not a document for its own sake. Write only the sections the work type needs; a bug fix may need three lines.

## Create it
`pes spec <kind> "<title>"` where kind is one of `feature | bug | refactor | architecture | migration | debt`. Fill in the generated file; do not paste it into chat only.

## Spec sections (concise)
- **Problem**: who is affected, what hurts, evidence. Two to four sentences.
- **Requirements**: functional and non-functional, as short numbered statements. Each must be testable.
- **Acceptance criteria**: observable outcomes, given/when/then or checklist. These become tests.
- **Constraints**: technology, compatibility, deadlines, standards ids that apply (`pes standards show <ID>`).
- **API contracts**: routes, payloads, status and error shapes, or public types.
- **Data model**: new or changed entities, migration approach.
- **Security**: trust boundaries, who may do what, sensitive data.
- **Test scenarios**: happy, edge, failure, abuse cases.
- **Out of scope / open questions**: what you will not do; what needs an answer before coding.

## Flows by work type
Every flow ends with `pes validate` clean and a report with evidence.

**Feature.** Full spec. Slice vertically; acceptance criteria become tests; `pes validate --phase fast` per slice. See `feature-development`.

**Bug.** Spec = symptom, expected vs actual, reproduction, root cause (not just the trigger). Write the failing regression test first (`PES-TEST-004`); fix the cause; show red then green. Check for the same defect elsewhere. If the bug was a missed rule, run `continuous-improvement`.

**Refactor.** Spec = smell, goal, stop condition, "behaviour unchanged". Pin behaviour with tests first; small steps; no behaviour changes mixed in. Validation: same tests before/after, targeted checks improve. See `refactoring`.

**Architecture improvement.** Spec = forces and current pain; options; chosen design; enforcement. Record with `pes adr "<title>"`. Migrate incrementally behind stable interfaces; add the dependency rule as a test. Validation: dependency tests pass and fail on a deliberate violation. See `architecture-design`.

**Migration** (data, framework, platform). Spec = from/to, phases, compatibility window, rollback, how correctness is compared (row counts, checksums, dual-run). Use expand/contract for data (`database-engineering`). Validation: dry run on realistic data, rollback rehearsed, old and new paths verified in parallel before cutover.

**Technical debt.** Spec = the debt, its cost (incidents, slow changes), the smallest payoff that removes most of the cost. Time-box. Prefer converting the debt into a check so it cannot return. Validation: the measurable symptom improves; check or test added.

## Judgment checks
- Can each requirement be tested? If not, rewrite it.
- Would the spec still make sense to someone who has not seen this conversation?
- Is anything specified that no one asked for?

## Verify
`pes validate --phase fast` during, `pes validate` at the end. Map every acceptance criterion to a test or a command output in the report.
