+++
id = "PES-OBS-002"
name = "Health endpoints"
category = "observability"
level = "recommended"
layer = "design"
summary = "Expose liveness and readiness endpoints that orchestrators and monitors can poll."
applies_to = ["backend"]
version = "1.0.0"
tools = ["ASP.NET Core AddHealthChecks", "MapHealthChecks"]
references = ["https://learn.microsoft.com/aspnet/core/host-and-deploy/health-checks"]
+++
## Rationale
Orchestrators and load balancers need to know whether the process is alive (liveness) and able to serve (readiness, for example database reachable). Keep them cheap and free of sensitive details.

## Correct
```csharp
builder.Services.AddHealthChecks().AddDbContextCheck<AppDb>();
app.MapHealthChecks("/health/live", new() { Predicate = _ => false }).AllowAnonymous();
app.MapHealthChecks("/health/ready").AllowAnonymous();
```

## Incorrect
No endpoint, or one that returns 200 without checking anything the service depends on.

## Enforcement
`file_contains` for `MapHealthChecks` in the dotnet plugin.
