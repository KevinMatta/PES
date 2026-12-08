+++
id = "PES-FE-011"
name = "No effects in product code"
category = "frontend"
level = "mandatory"
layer = "static"
summary = "Keep useEffect and its relatives in src/core hooks; product code never calls them."
applies_to = ["react"]
version = "1.0.0"
tools = ["ESLint", "pes validate"]
exceptions = "none"
+++
## Rationale
Effects need judgement about timing, dependencies and cleanup, which agents get wrong quietly. Banning them in product code leaves a few reviewed hooks in `src/core`.

## Correct
```ts
const { data, loading } = useResource(listTasks, NO_TASKS);
const total = data.length;
```

## Incorrect
```ts
useEffect(() => setTotal(tasks.length), [tasks]);
```

## Enforcement
React: ESLint `pes/no-effects` and the check `react.no-effects`.
