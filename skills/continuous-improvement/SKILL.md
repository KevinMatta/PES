---
name: continuous-improvement
description: Use when a human corrects the agent, a bug escapes, a review comment repeats, or a standard fails in practice - to turn the problem into lasting prevention (check, test, design change) instead of a longer instruction.
---

# Continuous improvement

Principle: a correction becomes a check, not a longer instruction. Prose is the weakest layer; use it last (`PES-AI-003`, `PES-GOV-006`).

## Procedure
1. **Capture the problem concretely.** `pes learn "<problem>"` records it. Include: what went wrong, an example (file/diff), what the correct result looks like.
2. **Root cause.** Ask why until you reach something systemic: missing check, ambiguous standard, template allowed it, no test, missing context. "The agent made a mistake" is not a root cause.
3. **Existing standard?** `pes standards show <ID>` for the likely id (search by category). Outcomes:
   - none exists: a candidate new standard;
   - exists but wrong: fix the standard;
   - exists but incomplete: extend it;
   - exists and correct but not enforced: add or fix enforcement. This is the most common case.
4. **Pick the strongest practical prevention**, in this order:
   1. design elimination: change the template, types or API so the mistake cannot be expressed;
   2. lint or analyzer rule, or a core check (`forbid_pattern`, `file_contains`, `max_lines`, a `command` check);
   3. automated test (architecture test, contract test);
   4. verification step in the workflow (`pes validate` phase, CI gate);
   5. prose in a skill or AGENTS.md, only for judgment calls no tool can decide.
5. **Write the regression test for the rule.** Native checks guarding a mandatory standard need pass and fail fixtures (`pes standards verify` runs them). The fail fixture is the original mistake.
6. **Evaluate false positives before making it mandatory.** Run the rule on this repo and on a few other projects. Count hits, read each, classify true/false. Start as `recommended` or severity `warning`; promote to `mandatory`/`error` only when false positives are rare and the message tells the agent exactly how to fix it.
7. **Update the docs and skills** that described the old behaviour, linking to the standard id instead of copying its text (`PES-DOC-003`). Keep AGENTS.md compact (`PES-AI-002`).
8. **Release.** Standards are versioned: bump the version, note the change. Do not silently change meaning of an existing id.

## Never
- Auto-promote an agent's suggestion to a global rule. A suggestion is a hypothesis; a human decides after step 6.
- Add a prose rule to compensate for a missing check.
- Make a rule mandatory without an escape hatch: exceptions are recorded with a reason (`PES-GOV-002`).
- Raise the rule's strictness to "fix" one project's case; scope it with `applies_to` or a profile instead.

## Judgment checks
- Would this prevention have stopped the original mistake? Replay it.
- Does it block legitimate code? Find one counterexample on purpose.
- Is the message written so an agent can act on it without asking?

## Verify
`pes standards verify` clean for your changes; `pes validate` on a project that should pass still passes and on the reproduction fails with the new message.

## Report
Root cause, standard id (new or changed), prevention level chosen and why higher levels were not feasible, fixtures added, false-positive evaluation results, docs updated.
