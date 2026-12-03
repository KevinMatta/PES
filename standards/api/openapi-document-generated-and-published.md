+++
id = "PES-API-005"
name = "OpenAPI document generated and published"
category = "api"
level = "mandatory"
layer = "design"
summary = "Generate the OpenAPI document from the code and serve it, so the contract is never hand-written."
applies_to = ["api"]
version = "1.0.0"
tools = ["ASP.NET Core AddOpenApi", "MapOpenApi"]
references = ["https://learn.microsoft.com/aspnet/core/fundamentals/openapi/overview"]
exceptions = "none"
+++
## Rationale
A machine-readable contract is the source for typed clients (FE-006), docs (DOC-004) and contract tests. Generating it from code prevents drift.

## Correct
```csharp
builder.Services.AddOpenApi();
var app = builder.Build();
app.MapOpenApi();   // serves /openapi/v1.json
```

## Incorrect
A hand-maintained `openapi.yaml` that nobody updates, or no contract at all.

## Enforcement
Dotnet checks verify `AddOpenApi` and `MapOpenApi` are present (config-presence). Coverage for non-.NET backends is by review: the generated document is committed or served.
