---
name: feature-development
description: Use when implementing a new user-visible or API-visible capability end to end - from spec to merged, validated change. For bug fixes, refactors or migrations use spec-driven-development to pick the right flow.
---

# Feature development

The execution protocol (context, standards, plan, validate, report) is already in AGENTS.md. This skill adds what is specific to building a feature.

## Procedure
1. **Spec first.** `pes spec feature "<title>"` creates the spec. Fill problem, requirements, acceptance criteria and constraints. If the request is ambiguous, resolve it in the spec or ask; do not guess silently. Details: `spec-driven-development`.
2. **Scope the change.** `pes context "<title>"` for files, tests and standards. Read neighbouring features and copy their structure, naming and error handling.
3. **Slice vertically.** Deliver the thinnest end-to-end path first (contract, logic, persistence, UI), then widen. Each slice should be independently shippable and testable.
4. **Tests from acceptance criteria.** Turn each criterion into a test before or alongside the code. Cover the unhappy paths named in the spec (invalid input, unauthorized, not found, conflict). Risk guides depth: see the `testing` skill.
5. **Cross-cutting checks, by what you touched:**
   - new endpoint: authn/authz explicit, input validated, error contract consistent (`backend-engineering`, `security-audit`);
   - new screen or component: states, accessibility, typed forms (`frontend-engineering`);
   - schema change: versioned, backward-compatible migration (`database-engineering`);
   - new dependency: justify and pin it (`pes standards show PES-DEP-001`).
6. **Docs.** Update README or API docs only where behaviour users rely on changed; record architectural choices with `pes adr "<title>"`.
7. **Self-review the diff** against the spec: every requirement has code and a test; nothing outside scope; no leftovers (debug output, commented code, unused files).

## Judgment checks
- Is anything built that the spec does not ask for? Remove it (`PES-SIMPLE-003`).
- Would a flag or setting be needed, or is a decision just being avoided? (`PES-SIMPLE-004`)
- Is the change reversible if it misbehaves in production?

## Verify
- `pes validate --phase fast` after each slice.
- Run the feature's tests, then the full suite.
- `pes validate` before declaring done; it must be clean or each failure explained with a recorded exception.
- For UI work, attach screenshots or a recording of the main flow (`PES-AI-006`).

## Report
Spec path, acceptance criteria each mapped to a test name, files changed, `pes validate` and test output, known limitations or follow-ups.
