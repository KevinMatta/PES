# When to use which architecture

Start from the profile's default. Move up only when a named force requires it. Every step up has a running cost.

## Structure of a deployable
| Option | Use when | Avoid when |
|---|---|---|
| Plain layered / minimal API | Small CRUD-heavy service, one team | Logic is growing and layers leak into each other |
| Vertical slice | Features change independently; each slice has its own shape | Heavy shared domain rules that every slice must respect |
| Modular monolith | Several business areas, one team or few, one deploy; boundaries must be explicit | A module needs independent scaling or a different runtime |
| Microservices | Independent deploy and scaling are required AND teams/ownership are separate AND you can run the operational overhead (tracing, contracts, versioning) | One team, shared database, "for future scale" |

Default progression: layered -> vertical slice or modular monolith -> extract a service only when a module's boundary has been stable and a force (scale, team, compliance) demands it. Extracting from a well-bounded modular monolith is cheap; merging badly cut services is not.

## Patterns, each needs a problem
- Clean / hexagonal (ports and adapters): justified when the domain has real rules worth testing without I/O, or when infrastructure is likely to be swapped or faked. Not justified for a thin CRUD wrapper; there it only adds pass-through layers.
- DDD tactical (entities, aggregates, value objects): justified by complex invariants and a domain language shared with experts. Strategic parts (bounded contexts, naming) are useful even in small systems.
- CQRS: justified when read and write models differ materially (shapes, scale, consistency). A separate read query is not CQRS overhead; separate stores and sync are.
- Event sourcing / message buses: justified by audit-as-data, temporal queries or decoupled async workflows. Costs: versioning of events, replay, eventual consistency.
- Repository over an ORM: justified when it hides non-trivial query logic or enables testing; skip when it only forwards calls.

## Decision questions
1. Which force is not met by the current structure? (If none, stop.)
2. What is the cheapest change that meets it?
3. How do we detect erosion? (architecture test, import rule, cycle check)
4. How do we undo it?

Record non-trivial choices with `pes adr "<title>"` (`PES-PATT-002`, `PES-ARCH-004`).
