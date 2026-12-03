---
name: frontend-engineering
description: Use when building or changing UI - components, pages, forms, routing, client state, API integration, accessibility, responsiveness. Covers structure, state, accessibility and visual verification.
---

# Frontend engineering

## Procedure
1. `pes context "<task>"` and read a comparable existing component, its template, tests and styles. Reuse existing components and design tokens before creating new ones (`pes standards show PES-FE-008`).
2. **Structure.** Keep components small. Separate presentational components (inputs/outputs only) from containers that fetch data and hold state (`PES-FE-001`). Business logic and HTTP calls do not live in components (`PES-ARCH-002`); put them in services or stores.
3. **State.** One source of truth per piece of state; derive the rest (`PES-FE-002`). Prefer the change-detection strategy the stack recommends as default (OnPush or signals in Angular, `PES-FE-009`).
4. **Data in and out.** Use typed API clients or generated types (`PES-FE-006`). Handle HTTP errors centrally, not per call site (`PES-FE-005`). Every async view has loading, empty, error and success states.
5. **Forms.** Typed forms with validation messages tied to fields (`PES-FE-004`). Server-side validation remains authoritative.
6. **Accessibility.** Semantic elements first, then ARIA; keyboard operable, visible focus, labels for inputs, sufficient contrast, announced dynamic changes. Lint rules enforce part of it (`PES-FE-003`); the rest you check by tabbing through the UI.
7. **Security.** Never inject raw HTML or bypass the framework's sanitizer (`PES-SEC-003`); no `eval` or `new Function` (`PES-SEC-012`).
8. **Performance.** Lazy-load routes and heavy features (`PES-FE-010`, `PES-PERF-008`); unsubscribe or use auto-cleaning constructs (`PES-PERF-009`); respect bundle budgets (`PES-PERF-006`). Measure before optimizing (see `performance-analysis`).
9. **Responsive.** Check a narrow and a wide viewport when layout matters (`PES-FE-007`).
10. **Logging.** No `console.log` left in source (`PES-OBS-001`).

## Judgment checks
- Can a keyboard-only user complete the flow? Can a screen reader tell what changed?
- What does the user see on slow network, failure, empty data, very long text?
- Is this component doing two jobs?

## Verify
- `pes validate --phase fast`, then `pes validate`.
- Run unit/component tests; add an end-to-end test only for critical user journeys (`PES-TEST-009`).
- Run the app and look at it. Capture screenshots or a recording of the changed flow in desktop and mobile widths and attach them (`PES-AI-006`). Type checks and tests do not prove the UI looks or behaves right.

## Report
What changed visually and behaviourally, screenshots, a11y checks performed, test and `pes validate` output, states not verified.
