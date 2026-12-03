+++
id = "PES-OBS-003"
name = "OpenTelemetry traces and metrics"
category = "observability"
level = "contextual"
layer = "runtime"
summary = "Emit OpenTelemetry traces and metrics when the system runs across services or needs production diagnosis."
applies_to = ["backend"]
version = "1.0.0"
tools = ["OpenTelemetry .NET SDK"]
references = ["https://learn.microsoft.com/dotnet/core/diagnostics/observability-with-otel"]
+++
## Rationale
Observability is proportional to project size: a single-process internal tool is well served by structured logs and health endpoints (OBS-001, OBS-002). Add tracing and metrics when requests cross processes or when production questions cannot be answered from logs.

## Correct
```csharp
builder.Services.AddOpenTelemetry()
    .WithTracing(t => t.AddAspNetCoreInstrumentation().AddHttpClientInstrumentation())
    .WithMetrics(m => m.AddAspNetCoreInstrumentation())
    .UseOtlpExporter();
```

## Incorrect
Adding a full telemetry stack to a small tool with one user, or none to a multi-service system.

## Enforcement
Chosen per environment (OBS-006); verified by review and runtime inspection.
