+++
id = "PES-SEC-002"
name = "Validate all input at trust boundaries"
category = "security"
level = "mandatory"
layer = "design"
summary = "Validate and constrain every external input (HTTP, files, queues, config) at the boundary, before it reaches domain code."
applies_to = ["*"]
version = "1.0.0"
tools = ["DataAnnotations", "ASP.NET Core model validation", "Angular typed forms"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/Input_Validation_Cheat_Sheet.html"]
exceptions = "none"
+++
## Rationale
Injection, overflow and logic bugs start with data nobody checked. Validate at the edge using allow-lists (type, length, range, format), reject on failure, and keep domain code free of defensive parsing. Client-side validation is a UX aid, never a control.

## Correct
```csharp
public sealed record CreateOrder(
    [property: Required, StringLength(100)] string Customer,
    [property: Range(1, 1000)] int Quantity);

app.MapPost("/orders", (CreateOrder req) => /* already validated */ Results.Created());
```

## Incorrect
```csharp
app.MapPost("/orders", async (HttpRequest r) =>
{
    var qty = int.Parse(r.Query["qty"]!);   // unchecked, throws, unbounded
    return Results.Ok(await Save(r.Query["customer"]!, qty));
});
```

## Enforcement
For .NET, `dotnet` checks look for validation configuration (config-presence checks). Coverage for non-.NET backends is by review. Frontend forms follow FE-004; the server always re-validates.
