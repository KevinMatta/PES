+++
id = "PES-TEST-006"
name = "Coverage floor set per profile, never universal"
category = "testing"
level = "contextual"
layer = "test"
summary = "Choose a coverage floor per project profile and treat it as a floor, not a goal."
applies_to = ["*"]
version = "1.0.0"
tools = ["coverlet", "Jest/Vitest coverage thresholds"]
+++
## Rationale
A single universal percentage is gamed or is wrong for some projects. A floor chosen for the profile (higher for domain-heavy code, lower for glue and UI) prevents regression of coverage. Coverage shows what is untested, not what is well tested; pair it with TEST-002.

## Correct
```json
{ "coverageThreshold": { "global": { "lines": 70 } } }
```

## Incorrect
```
"All repositories must reach 90%" leads to assertion-free tests written to hit the number.
```

## Enforcement
- .NET: coverlet with a threshold in the test run.
- TypeScript: coverage thresholds in the Jest or Vitest config.
