+++
id = "PES-API-002"
name = "Consistent error contract (RFC 9457 problem details)"
category = "api"
level = "mandatory"
layer = "design"
summary = "Return errors as RFC 9457 problem details with a stable shape across all endpoints."
applies_to = ["api"]
version = "1.0.0"
tools = ["ASP.NET Core AddProblemDetails"]
references = ["https://www.rfc-editor.org/rfc/rfc9457", "https://learn.microsoft.com/aspnet/core/fundamentals/error-handling"]
exceptions = "none"
+++
## Rationale
Clients and agents need one predictable error shape (`type`, `title`, `status`, `detail`) instead of ad hoc strings, HTML pages or stack traces. A global handler also guarantees unhandled exceptions never leak internals.

## Correct
```csharp
builder.Services.AddProblemDetails();
app.UseExceptionHandler();
app.UseStatusCodePages();
app.MapGet("/orders/{id}", (int id) => Results.Problem(statusCode: 404, title: "Order not found"));
```

## Incorrect
```csharp
return Results.BadRequest("something went wrong");        // bare string
app.UseDeveloperExceptionPage();                          // in production
```

## Enforcement
Dotnet checks verify `AddProblemDetails` is configured (config-presence). Coverage for non-.NET backends is by review: one error format, no stack traces in responses.
