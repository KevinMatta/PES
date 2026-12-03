---
name: documentation
description: Use when writing or updating README files, ADRs, API docs, runbooks or code comments, or when a change makes existing docs wrong. Documents why and how to use; never duplicates standards or restates code.
---

# Documentation

Docs rot unless they are small, linked to a single source and checked. Prefer generating from the source of truth.

## Procedure
1. **Decide what kind of doc, and for whom.** README (setup, run, test), ADR (a decision and why), API docs (the contract), runbook (operate and troubleshoot), comment (why this code is surprising). One purpose per document.
2. **Find what is already written.** `pes context "<task>"` for the docs near the code. Update in place; do not create a parallel document.
3. **README.** Must let a newcomer set up, run and test the project with copy-pasteable commands (`pes standards show PES-DOC-001`). Verify each command by running it.
4. **ADR.** Create with `pes adr "<title>"`. Cover context, options considered, decision, consequences. Write it when the decision is hard to reverse or deviates from the profile (`PES-DOC-002`, `PES-ARCH-004`). Never edit an accepted ADR's decision; supersede it with a new one.
5. **API docs.** Generated from the contract (OpenAPI), not hand-maintained (`PES-DOC-004`, `PES-API-005`). Add descriptions and examples in the source annotations.
6. **Operational docs.** For services: how to run, configure, observe, recover; known failure modes and the first diagnostic command (`PES-DOC-005`).
7. **Comments.** Explain why, never what. If a comment restates the code, rename or refactor instead. If it states a rule, make the rule a check; do not leave it as a comment (`PES-DOC-006`).
8. **Do not copy standards.** Link to the id (`pes standards show <ID>`) instead of pasting rules; copies drift (`PES-DOC-003`).
9. **Keep it short.** Cut anything the reader can get from the code, the type signature or a command's `--help`. Prefer examples over prose. Use consistent headings so readers can scan.

## Judgment checks
- Could someone act on this document without asking the author?
- Which sentence will become false first when the code changes? Remove or generate it.
- Is the doc where the reader will look (next to the code, linked from the README)?

## Verify
- Run every command and open every link you wrote.
- `pes validate --phase fast`: checks for README and ADR presence run here; `pes validate` before finishing.
- If AGENTS.md or agent instructions changed, the sync check must pass (`PES-GOV-003`).

## Report
Documents created or changed, commands you executed to confirm them, `pes validate` output, anything intentionally left undocumented.
