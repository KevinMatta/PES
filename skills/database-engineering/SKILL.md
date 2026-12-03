---
name: database-engineering
description: Use when designing schemas, writing or reviewing migrations, queries, indexes, transactions or data access code, or when a query is slow. Covers backward-compatible migrations and safe data access.
---

# Database engineering

## Procedure
1. **Read the current model.** `pes context "<task>"` to find schema definitions, migrations, repositories and tests. Follow the project's migration tool and naming.
2. **Schema design.**
   - Put integrity in the database: primary and foreign keys, unique, not null, check constraints (`pes standards show PES-DB-002`). Application checks alone are not enough.
   - Index columns used for lookups, joins and sorting that matter; verify with the query plan, and weigh write cost (`PES-DB-003`).
   - Choose types for the data (money as decimal, time with explicit zone semantics, ids stable and non-guessable when exposed).
3. **Migrations are versioned code** (`PES-DB-001`). Never change the schema by hand or by editing an already applied migration; add a new one. Name and order them by the tool's convention. Run them on a copy of realistic data when they touch large tables.
4. **Backward-compatible migrations** (expand/contract, `PES-DB-005`). Deploys are not atomic with schema changes, so old code runs against the new schema:
   - expand: add nullable column or new table, dual-write if needed, backfill;
   - switch reads;
   - contract: drop the old column in a later release.
   Renames and type changes are expand/contract, not one step. State the rollback path.
5. **Queries.** Parameterized only, never string-built SQL (`PES-SEC-004`). Select needed columns, bound result sets with pagination (`PES-PERF-004`). Watch for N+1 patterns: query count per request should not grow with result size (`PES-PERF-003`).
6. **Transactions.** Make boundaries explicit (`PES-DB-004`): one transaction per use case, short, no external calls or user waits inside. Know the isolation level your correctness assumes. Handle deadlock or conflict retries deliberately.
7. **Connections.** Use pooled, managed connections; never hold one across long operations (`PES-DB-006`).
8. **Least privilege.** The application role gets only the rights it needs; migrations run under a separate privileged role (`PES-SEC-010`).
9. **Data safety.** Destructive changes (drop, truncate, irreversible backfill) need a backup or restore plan stated in the spec or ADR.

## Judgment checks
- If this migration fails halfway, what state is the database in?
- Can the previous app version still run after this migration?
- What is the query plan on production-sized data?

## Verify
- Apply migrations from scratch and on top of the previous version; run the integration tests against a real engine of the same kind as production.
- Show the query plan or query count for changed hot queries (`performance-analysis`).
- `pes validate --phase fast`, then `pes validate`.

## Report
Migration files, expand/contract stage, rollback path, plans or query counts, test and `pes validate` output.
