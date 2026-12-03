# Standards plan (catalogue v0.1.0)

Columns: ID — name — level — layer — applies_to — enforcement idea. `M` mandatory, `R` recommended, `C` contextual.
`*` = all ecosystems. Directory = category name below. Mandatory without any plugin check needs `manual_review_reason`.
Plugin authors: add checks for the ids relevant to your ecosystem; standards authors: write exactly these ids.

## quality (QUAL)
- QUAL-001 Warnings are errors — M static — * — dotnet TreatWarningsAsErrors; TS `strict` + eslint max-warnings 0
- QUAL-002 Strict type safety — M static — * — C# `<Nullable>enable`; TS strict, noImplicitAny
- QUAL-003 Consistent formatting via tooling — M static — * — .editorconfig / Prettier + format check
- QUAL-004 Shared analyzer/lint configuration at repo level — M static — * — Directory.Build.props, eslint.config.js
- QUAL-005 Reproducible builds — M static — * — global.json, lockfile committed
- QUAL-006 Dead code and unused dependencies detected — R static — * — IDE0051/CS8019 style analyzers, eslint no-unused-vars

## clean-code (CLEAN)
- CLEAN-001 Meaningful names — R instructions — * — naming rules in editorconfig/eslint; review
- CLEAN-002 Small focused functions — R static — *
- CLEAN-003 File size limit (single responsibility per file) — M static — * — max_lines (400 src files)
- CLEAN-004 Explicit dependencies (no service locator, no hidden global state) — R design — *
- CLEAN-005 Consistent error handling (no swallowed exceptions) — M static — * — forbid empty catch / `catch {}`
- CLEAN-006 No commented-out code — R static — *
- CLEAN-007 Predictable behavior: no hidden side effects — C instructions — *

## solid (SOLID)
- SOLID-001 Single Responsibility — R design — *
- SOLID-002 Open/Closed — R design — *
- SOLID-003 Liskov Substitution — R design — *
- SOLID-004 Interface Segregation — R design — *
- SOLID-005 Dependency Inversion — R design — * — pairs with ARCH-001

## simplicity (SIMPLE)
- SIMPLE-001 DRY applies to knowledge, not text — R instructions — *
- SIMPLE-002 KISS — R instructions — *
- SIMPLE-003 YAGNI: no speculative abstractions — R instructions — *
- SIMPLE-004 No unjustified configuration or feature flags — C instructions — *

## complexity (CPLX)
- CPLX-001 Cyclomatic complexity limit — M static — * — Roslyn CA1502 / eslint `complexity`
- CPLX-002 Nesting depth limit — M static — * — eslint `max-depth`; dotnet via CPLX-001 (state this)
- CPLX-003 Parameter count limit — M static — * — eslint `max-params`; dotnet records/parameter objects
- CPLX-004 Function length limit — R static — * — eslint `max-lines-per-function`
- CPLX-005 Guard clauses and early returns — R static — * — eslint `no-else-return`
- CPLX-006 Large switch statements replaced by lookup/strategy/pattern matching — R design — *
- CPLX-007 Complex boolean expressions named/extracted — R instructions — *

## patterns (PATT)
- PATT-001 A pattern needs a problem it solves — R instructions — *
- PATT-002 Non-trivial pattern choices recorded in an ADR — C instructions — *

## architecture (ARCH)
- ARCH-001 Dependency rules enforced by tests/analysis — M test — * — dotnet arch tests / `forbid_pattern` on usings; angular eslint boundaries or forbid_pattern on imports
- ARCH-002 No business logic in controllers/components — M static — * — forbid patterns (e.g. DbContext in controllers, HttpClient in components)
- ARCH-003 Explicit module boundaries and public surface — R design — *
- ARCH-004 Architecture proportional to the profile; deviations recorded — M instructions — * — manual_review_reason (ADR review)
- ARCH-005 Single composition root for dependency injection — R design — *
- ARCH-006 No circular dependencies — M static — * — angular eslint import/no-cycle or madge; dotnet projects cannot cycle (state this)

## testing (TEST)
- TEST-001 Automated test suite exists and runs in CI — M test — *
- TEST-002 Tests assert behavior (no empty or tautological tests) — M static — * — forbid_pattern for `expect(true)`, `Assert.True(true)`, empty `it(`
- TEST-003 Test effort proportional to risk (pyramid) — R instructions — *
- TEST-004 Every bug fix ships a regression test — M instructions — * — manual_review_reason (diff review protocol)
- TEST-005 Contract tests for API consumers — C test — api
- TEST-006 Coverage floor set per profile, never universal — C test — *
- TEST-007 Deterministic tests: no sleeps, real clocks or network — R static — * — forbid Thread.Sleep/Task.Delay in tests, setTimeout without fake timers
- TEST-008 Mutation testing for critical logic — C test — *
- TEST-009 End-to-end tests for critical user journeys — C test — *
- TEST-010 Performance tests where a budget exists — C test — *

## security (SEC)
- SEC-001 No secrets in source — M static — * — core no_secrets check
- SEC-002 Validate all input at trust boundaries — M design — * — dotnet validation present; manual_review_reason where not checkable
- SEC-003 Output encoding; no unsafe HTML injection — M static — frontend — forbid innerHTML / bypassSecurityTrust*
- SEC-004 Parameterized data access, no string-built SQL — M static — dotnet,database — forbid FromSqlRaw with interpolation/concatenation
- SEC-005 Authentication and authorization explicit on every endpoint — M design — api — fallback authorization policy
- SEC-006 CSRF protection when using cookie auth — C design — *
- SEC-007 Secure configuration: HTTPS/HSTS, restrictive CORS, security headers — M static — api,frontend
- SEC-008 Rate limiting on public endpoints — R design — api
- SEC-009 Audit logging of security-relevant actions — C design — api
- SEC-010 Least privilege for credentials and data access — R instructions — *
- SEC-011 Dependency vulnerability scanning — M static — * — `dotnet list package --vulnerable`, `npm audit` (command, full phase)
- SEC-012 No dynamic code evaluation — M static — frontend — forbid eval/new Function

## dependencies (DEP)
- DEP-001 New dependencies justified and versions pinned — R instructions — *
- DEP-002 License compliance — C static — *
- DEP-003 SBOM generation — C static — *
- DEP-004 Automated dependency update configuration — R static — * — .github/dependabot.yml
- DEP-005 Container image security — C static — *

## performance (PERF)
- PERF-001 Async end-to-end; never block on async — M static — dotnet — forbid `.Result`, `.Wait()`, `.GetAwaiter().GetResult()` in src
- PERF-002 Dispose resources; HttpClient via factory — R static — dotnet
- PERF-003 Avoid N+1 queries — R instructions — database
- PERF-004 Paginate unbounded collections — R design — api
- PERF-005 Caching with explicit invalidation — C design — *
- PERF-006 Performance budgets defined and enforced — M static — frontend — angular.json budgets; backend: documented in README (R behaviour)
- PERF-007 No speculative optimization; measure first — R instructions — *
- PERF-008 Lazy-loaded routes/features — R static — frontend
- PERF-009 Subscriptions and listeners cleaned up — R static — frontend
- PERF-010 CancellationToken/abort propagated — R static — *
- PERF-011 Shared mutable state is synchronized or avoided — R instructions — *

## api (API)
- API-001 DTOs at the boundary; never expose persistence entities — R design — api
- API-002 Consistent error contract (RFC 9457 problem details) — M design — api — dotnet AddProblemDetails
- API-003 Correct HTTP semantics (verbs, status codes) — R instructions — api
- API-004 API versioning strategy — C design — api
- API-005 OpenAPI document generated and published — M design — api — dotnet AddOpenApi + MapOpenApi
- API-006 Pagination, filtering, sorting conventions — R design — api
- API-007 Idempotency for retried unsafe operations — C design — api
- API-008 Backward-compatible contract changes — C test — api

## frontend (FE)
- FE-001 Small components; presentational vs container split — R design — frontend
- FE-002 Explicit state management, single source of truth — R design — frontend
- FE-003 Accessibility rules enforced by lint — M static — frontend — angular-eslint template accessibility
- FE-004 Typed and validated forms — R static — frontend
- FE-005 Centralized HTTP error handling — R design — frontend
- FE-006 Type-safe API integration — R design — frontend
- FE-007 Responsive layout — C design — frontend
- FE-008 Design tokens / design system — C design — frontend
- FE-009 OnPush change detection (or signals) by default — M static — frontend — angular-eslint prefer-on-push-component-change-detection
- FE-010 Routing: lazy loading and guards — R design — frontend

## database (DB)
- DB-001 Schema changes via versioned migrations — M design — database — manual_review_reason if no ORM migrations folder to check
- DB-002 Referential integrity and constraints in the schema — R design — database
- DB-003 Indexes for queried columns — R design — database
- DB-004 Explicit transaction boundaries — R design — database
- DB-005 Backward-compatible migrations (expand/contract) — R design — database
- DB-006 Managed connections and pooling — R design — database

## observability (OBS)
- OBS-001 Structured logging; no console output — M static — * — forbid Console.Write*/console.log in src
- OBS-002 Health endpoints — R design — backend
- OBS-003 OpenTelemetry traces and metrics — C runtime — backend
- OBS-004 Error monitoring — C runtime — *
- OBS-005 Correlation ids across logs and requests — R runtime — backend
- OBS-006 Observability profile chosen per environment — R instructions — *

## documentation (DOC)
- DOC-001 README with setup, run and test — M static — * — core check
- DOC-002 ADRs for architecture decisions — M static — * — core check
- DOC-003 Do not duplicate standards; link to them — R instructions — *
- DOC-004 API documentation generated from the contract — R design — api
- DOC-005 Operational and troubleshooting docs — C instructions — *
- DOC-006 Comments explain why, never what; rules live in lint messages — R instructions — *

## governance (GOV)
- GOV-001 Project lock file valid (.pes/pes.toml) — M static — * — core
- GOV-002 Deviations recorded with reason in exceptions.toml — M static — * — manual_review_reason: enforced at load time (invalid file aborts every command)
- GOV-003 Agent instructions in sync with canonical source — M static — * — core
- GOV-004 CI runs the quality gates — M static — * — core
- GOV-005 Work type determines the flow (spec for features, etc.) — C instructions — *
- GOV-006 Corrections become checks (learning loop) — R instructions — *

## ai-agents (AI)
- AI-001 Agent execution protocol; completion requires verifiable evidence — M instructions — * — manual_review_reason (protocol in AGENTS.md; `pes validate` output is the evidence)
- AI-002 AGENTS.md stays compact — M static — * — core
- AI-003 Anything enforceable is code, not prose — R instructions — *
- AI-004 Skills are small and loaded on demand — R instructions — *
- AI-005 No critical standard depends on one agent's features — R instructions — *
- AI-006 UI changes ship verification artifacts (screenshots/recordings) — C runtime — frontend
