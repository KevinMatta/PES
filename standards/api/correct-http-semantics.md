+++
id = "PES-API-003"
name = "Correct HTTP semantics (verbs, status codes)"
category = "api"
level = "recommended"
layer = "instructions"
summary = "Use verbs and status codes for what they mean: GET is safe, 201 creates, 404 is missing, 409 conflicts."
applies_to = ["api"]
version = "1.0.0"
tools = []
+++
## Rationale
Standard semantics let caches, proxies, clients and generated SDKs behave correctly without custom knowledge. GET must not change state; PUT and DELETE are idempotent; 4xx means the client can fix it, 5xx means the server failed.

## Correct
```csharp
app.MapPost("/orders", Create).Produces<OrderDto>(StatusCodes.Status201Created);
app.MapDelete("/orders/{id}", Delete);   // 204 whether it existed or not
```

## Incorrect
`GET /orders/delete?id=3`, or returning `200` with `{ "error": "not found" }`.

## Enforcement
Review and API tests (TEST-005 contract tests where they exist).
