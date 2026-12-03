---
name: backend-engineering
description: Use when building or changing server-side code - HTTP APIs, services, background jobs, integrations, error handling, configuration, logging. Covers API contracts, boundaries and async correctness.
---

# Backend engineering

## Procedure
1. `pes context "<task>"` and read an existing endpoint or handler end to end before writing a new one. Copy its structure.
2. **Contract first.** Define request, response, status codes and error shape before code. DTOs at the boundary; never return persistence entities (`pes standards show PES-API-001`). Errors use the project's problem-details contract (`PES-API-002`). Use verbs and status codes by their HTTP meaning (`PES-API-003`).
3. **Keep layers honest.** Controllers/handlers parse, authorize, delegate and map results. Business rules live in the domain or application layer (`PES-ARCH-002`). Dependencies are explicit and injected, composed in one place (`PES-CLEAN-004`, `PES-ARCH-005`).
4. **Trust boundaries.** Validate all external input where it enters (`PES-SEC-002`). Declare authentication and authorization on every endpoint explicitly (`PES-SEC-005`). Details in `security-audit`.
5. **Async and resources.** Async all the way; never block on async (`PES-PERF-001`). Propagate cancellation (`PES-PERF-010`). Dispose resources; create HTTP clients through the factory/pooling mechanism the stack provides (`PES-PERF-002`).
6. **Collections.** Paginate anything unbounded (`PES-PERF-004`); adopt the project's filtering and sorting conventions (`PES-API-006`).
7. **Retries and unsafe operations.** If a client may retry a POST or a message may be redelivered, make the operation idempotent or say why not (`PES-API-007`).
8. **Failure handling.** Never swallow exceptions (`PES-CLEAN-005`). Map expected failures to explicit results; let unexpected ones reach the global handler, logged with context.
9. **Observability.** Structured logs, no console output (`PES-OBS-001`); correlation id on log lines (`PES-OBS-005`); never log secrets or personal data.
10. **Contract changes.** Additive changes are safe; removals and meaning changes need versioning or a deprecation path (`PES-API-004`, `PES-API-008`). Regenerate the OpenAPI document (`PES-API-005`).
11. **Persistence.** Anything touching schema or queries: see `database-engineering`.

## Judgment checks
- What does the caller see when this fails halfway? Is state consistent?
- Is each external call bounded by timeout and cancellation?
- Would two concurrent requests corrupt shared state? (`PES-PERF-011`)

## Verify
- `pes validate --phase fast` while working; `pes validate` before finishing.
- Tests at the right level: unit for rules, integration for the HTTP + persistence path, contract tests where consumers exist (`PES-TEST-005`). See `testing`.
- Exercise the endpoint once for real (test client or curl) and show status and body for success and at least one failure.

## Report
Contract summary (route, request, responses), standards ids applied, tests added, command output.
