+++
id = "PES-TEST-011"
name = "Tests cover failures and boundaries, not only the happy path"
category = "testing"
level = "mandatory"
layer = "test"
summary = "Test the limits and the ways things go wrong; the build fails below 80% branch coverage."
applies_to = ["react", "angular", "dotnet"]
version = "1.0.0"
tools = ["Vitest coverage", "Angular unit-test coverage", "coverlet.MTP"]
exceptions = "none"
+++
## Rationale
The happy path is the part that already works when someone tries it. Defects hide at limits and on failure paths. Branch coverage is the floor that catches an untested path; it does not prove the assertions are good.

## Check for each behaviour
- Empty, blank and missing input.
- Each limit: the last accepted value and the first rejected one.
- Wrong shape or type from outside (payloads, configuration, files).
- Not found, not authorised, conflict and duplicate.
- The dependency fails, is slow or recovers; the caller cancels.
- What the user keeps after a failure: typed text, previous data, a way to retry.

## Correct
```ts
it('keeps what the user typed when the server rejects the new task', async () => { /* ... */ });
it.each(['', '   ', 'x'.repeat(101)])('rejects %j', (title) => { /* ... */ });
```

## Incorrect
```ts
it('adds a task', async () => { /* only the case that works */ });
```

## Enforcement
`npm test` (React, Angular) and `dotnet test` fail below the branch threshold; `pes validate` checks the threshold is configured.
