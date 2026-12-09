+++
id = "PES-FE-011"
name = "No effects in product code"
category = "frontend"
level = "mandatory"
layer = "static"
summary = "Keep effects (useEffect, Angular effect) in core; product code never calls them."
applies_to = ["react", "angular"]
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
React: ESLint `pes/no-effects` and `react.no-effects`. Angular: ESLint `pes/no-effects` and `angular.no-effects` (use `computed`, `linkedSignal` or an event handler).
