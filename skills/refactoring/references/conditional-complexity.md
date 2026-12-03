# Reducing conditional complexity

`if/else` is not banned. A short conditional that reads clearly is the right tool. Act when branching grows hard to follow or trips the limits in `PES-CPLX-001` (cyclomatic), `PES-CPLX-002` (nesting), `PES-CPLX-005` (guard clauses), `PES-CPLX-006` (large switches), `PES-CPLX-007` (complex booleans).

## Techniques, by smell

**Deep nesting of the happy path -> guard clauses / early returns.**
Handle invalid or trivial cases first and return; the main logic stays at one indent level. Do not use early returns when they hide cleanup that must run; use the language's resource-scoping construct.

**Compound boolean condition -> named predicate.**
`if (user.isActive && !user.isLocked && plan.allows(feature))` becomes `if (canUse(user, feature))`. The name carries the intent; the lines stay testable alone.

**Switch/if-chain mapping a key to a value -> lookup table.**
A dictionary/map from key to value or function. Good when cases are data, not logic. Make unknown keys an explicit error.

**Switch on a type or tag, each branch with different behaviour -> polymorphism or strategy.**
Each variant owns its behaviour behind one interface; adding a variant adds a class, not another branch in five places. Worth it when the same switch appears in several places or variants grow. For two stable branches, keep the `if`.

**Behaviour depends on lifecycle status, transitions are constrained -> state pattern or explicit transition table.**
Keep the legal transitions in one place and test them as a table.

**Branching over a closed set of shapes -> pattern matching / exhaustive switch.**
Where the language supports it (C# switch expressions, TypeScript discriminated unions with an exhaustiveness check), let the compiler flag missing cases.

**Flag arguments (`doIt(x, true)`) -> two functions or an options type.**
The call site should say what happens.

**Repeated null/empty checks -> normalize at the boundary.**
Convert to a safe type once (empty collection, option type, default object) so inner code does not branch on absence.

## Choosing
| Situation | Prefer |
|---|---|
| 2-3 simple branches | keep `if/else`, add guard clause if nested |
| N cases mapping data | lookup table |
| Behaviour differs per variant, variants grow | strategy / polymorphism |
| Closed set, compiler support | pattern matching |
| Lifecycle with rules | state / transition table |

Each transformation needs behaviour pinned by tests first. Avoid introducing a hierarchy for a conditional that appears once (`PES-PATT-001`, `PES-SIMPLE-003`).
