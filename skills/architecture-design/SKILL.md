---
name: architecture-design
description: Use when choosing or changing system structure - module boundaries, layering, dependency direction, service split, or adopting a pattern such as Clean Architecture, DDD or CQRS. Not for routine feature work inside an existing structure.
---

# Architecture design

Architecture is proportional to the problem. The default answer is the simplest structure the project profile already prescribes; deviations need a recorded reason.

## When to use
- A new module, service, bounded context or layer is proposed.
- A dependency direction or boundary must change.
- Someone proposes a pattern (CQRS, event sourcing, hexagonal, microservices) without a stated problem.

## Procedure
1. Read what exists: `pes map` for modules and relationships, `pes context "<task>"` for the relevant files. Do not design against an imagined codebase.
2. State the problem in one paragraph: what is hard today, what forces (scale, team, deploy cadence, consistency, regulation) drive the change. If you cannot name a force, do not change the architecture.
3. List 2-3 options, always including "keep the current structure and extend it". For each: cost, what gets harder, how to undo it. See `references/when-to-use-which-architecture.md`.
4. Pick the smallest option that resolves the forces. A pattern is justified only by a problem it solves (`pes standards show PES-PATT-001`).
5. Make the decision enforceable, not narrative:
   - dependency rules as an architecture test or import check (`pes standards show PES-ARCH-001`);
   - no cycles (`PES-ARCH-006`); explicit public surface per module (`PES-ARCH-003`);
   - a single composition root (`PES-ARCH-005`).
6. Record it: `pes adr "<title>"`. Required when the choice deviates from the profile (`PES-ARCH-004`) or picks a non-trivial pattern (`PES-PATT-002`). The ADR states context, decision, rejected options, consequences.
7. If the change is large, write a spec first (see the `spec-driven-development` skill, architecture improvement flow) and migrate incrementally behind the existing interface.

## Judgment checks
- Does each new abstraction have at least two real callers or implementations today? If not, it is speculative (`PES-SIMPLE-003`).
- Can a new person find where a use case lives in one search?
- Does the boundary follow change frequency and ownership, not technical layers alone?
- Is the distributed option (network hop, eventual consistency) really needed, or is a module boundary enough?

## Verify
- `pes validate --phase fast` while working, `pes validate` before finishing.
- `pes audit <scope>` for a broader architecture review of a module or the repo.
- Run the dependency-rule tests; show they fail when a forbidden dependency is added (once, then revert).

## Report
The ADR path, the options rejected, the enforcement added (test or check id), and `pes validate` output.
