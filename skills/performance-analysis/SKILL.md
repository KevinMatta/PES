---
name: performance-analysis
description: Use when something is slow, uses too much memory, or a performance budget is at risk - latency, throughput, N+1 queries, bundle size, blocking calls. Measure first; never optimize on intuition.
---

# Performance analysis

Rule: no optimization without a measurement before and after (`pes standards show PES-PERF-007`). See `references/measure-first.md`.

## Procedure
1. **Define the problem as a number.** Which operation, which metric (p95 latency, throughput, memory, bundle KB, query count), what target or budget, under what load. If no budget exists, ask or propose one and record it (`PES-PERF-006`).
2. **Reproduce and baseline.** Build the smallest repeatable measurement (benchmark, load script, profiler run, bundle analyzer, query log). Record environment and the baseline result. If you cannot measure it, say so; do not claim a speedup.
3. **Locate the bottleneck** with a profiler or traces, not by reading code for suspicious lines. Use `pes context "<task>"` only to find the code once the hot path is known.
4. **Check the usual suspects against evidence:**
   - blocking on async or sync-over-async (`PES-PERF-001`, backend);
   - N+1 queries, missing index, unbounded result sets (`PES-PERF-003`, `PES-PERF-004`, `database-engineering`);
   - missing cancellation or timeouts (`PES-PERF-010`);
   - leaked resources, HTTP client misuse (`PES-PERF-002`);
   - contended shared state (`PES-PERF-011`);
   - frontend: bundle size, unlazy routes, uncleaned subscriptions, change-detection churn (`PES-PERF-008`, `PES-PERF-009`, `PES-FE-009`).
5. **Change one thing at a time.** Re-measure after each change; keep a change only if the number moves meaningfully beyond noise.
6. **Cache last.** Caching adds invalidation bugs; require an explicit invalidation rule (`PES-PERF-005`) and show the miss and hit paths are both correct.
7. **Protect the gain.** Add a test or budget that fails on regression where cheap (`PES-TEST-010`, bundle budgets). A benchmark nobody runs is not protection.

## Judgment checks
- Is the measured scenario representative of production data size and concurrency?
- Does the fix trade readability for a gain too small to matter?
- Did latency move or just shift elsewhere (e.g. memory, database load)?

## Verify
- Same measurement before and after, same environment.
- `pes validate --phase fast`; tests still pass (an optimization that breaks behaviour is a regression).
- Before finishing: `pes validate`.

## Report
Problem metric and target, baseline vs after numbers with method and environment, root cause, change made, residual risks, protection added. Never present estimates as measurements.
