+++
id = "PES-PERF-004"
name = "Paginate unbounded collections"
category = "performance"
level = "recommended"
layer = "design"
summary = "Collection endpoints must return bounded pages with a maximum page size."
applies_to = ["api"]
version = "1.0.0"
tools = []
+++
## Rationale
An endpoint that returns "all rows" works until the table grows, then times out or exhausts memory. Cap page size on the server regardless of what the client asks. Conventions are in API-006.

## Correct
```csharp
app.MapGet("/orders", async (int page, int pageSize, Db db, CancellationToken ct) =>
{
    pageSize = Math.Clamp(pageSize, 1, 100);
    return await db.Orders.OrderBy(o => o.Id).Skip((Math.Max(page, 1) - 1) * pageSize).Take(pageSize).ToListAsync(ct);
});
```

## Incorrect
```csharp
app.MapGet("/orders", (Db db) => db.Orders.ToListAsync());
```

## Enforcement
Design review and API tests; no generic static check.
