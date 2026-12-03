# Measure first

## The loop
1. State the question as a metric and a target.
2. Baseline under a repeatable workload.
3. Profile to find where time or memory goes.
4. Change one thing.
5. Re-measure the same way. Compare to the baseline.
6. Keep, revert or iterate.

## Making measurements trustworthy
- Same machine, same data size, same configuration for before and after. Note them in the report.
- Warm up (JIT, caches, connection pools) and discard the first runs, unless cold start is the thing measured.
- Repeat runs; look at the spread, not one number. Report percentiles (p50, p95, p99) for latency rather than only the mean.
- Isolate: measure the component, then the end-to-end path; a micro-benchmark win that does not move the end-to-end number is not a win.
- Use production-like data volume. Queries that are fast on 100 rows may scan on 10 million.
- Do not benchmark with debug builds, verbose logging or a profiler attached unless the profiler is the tool.

## Tool types (choose what the stack offers)
- CPU / allocation profiler or sampling tracer for the runtime in use.
- Database: the query plan (`EXPLAIN`-style output) and a query count per request.
- Load tool for HTTP throughput and latency.
- Frontend: the bundle analyzer, the framework's build budgets, and browser performance tooling for runtime cost.
- Distributed traces where they exist (`PES-OBS-003`).

## Smells that justify measuring (not fixing yet)
- A loop that calls the database or network per item.
- Collections returned whole with no limit.
- Synchronous waits on asynchronous work.
- Large dependencies pulled in for one function.

## What to write down
Baseline, after, method, environment, noise level, what was rejected and why. If you could not measure, say "not measured" and do not infer a speedup.
