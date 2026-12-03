+++
id = "PES-TEST-005"
name = "Contract tests for API consumers"
category = "testing"
level = "contextual"
layer = "test"
summary = "Verify the API contract against its consumers when they are independent."
applies_to = ["api"]
version = "1.0.0"
tools = ["Pact", "OpenAPI schema validation"]
references = ["https://docs.pact.io"]
+++
## Rationale
When consumers deploy separately from the API, a unit test cannot tell that a field was renamed. Contract tests capture what consumers rely on and fail in the provider build when it breaks. Skip when the API has a single consumer built and deployed together with it.

## Correct
```
Consumer publishes a pact: GET /orders/1 -> { id, total }.
Provider build verifies the pact in CI.
```

## Incorrect
```
Provider renames `total` to `amount`; every consumer breaks in production.
```

## Enforcement
Contract verification (Pact, or comparison of the generated OpenAPI document with a baseline) runs in the provider's test stage.
