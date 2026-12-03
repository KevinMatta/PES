+++
id = "PES-PERF-010"
name = "CancellationToken/abort propagated"
category = "performance"
level = "recommended"
layer = "static"
summary = "Pass cancellation tokens or abort signals through every async call chain."
applies_to = ["*"]
version = "1.0.0"
tools = ["Roslyn CA2016", "AbortSignal"]
references = ["https://learn.microsoft.com/dotnet/fundamentals/code-analysis/quality-rules/ca2016"]
+++
## Rationale
When a client disconnects or a timeout fires, work should stop. Unpropagated tokens keep database queries and HTTP calls running for nobody.

## Correct
```csharp
app.MapGet("/orders", (Db db, CancellationToken ct) => db.Orders.ToListAsync(ct));
```
```ts
const res = await fetch(url, { signal: controller.signal });
```

## Incorrect
```csharp
public async Task<List<Order>> ListAsync(CancellationToken ct) => await db.Orders.ToListAsync();  // ct dropped
```

## Enforcement
.NET: Roslyn CA2016 (forward the CancellationToken parameter) raised to error. Frontend: Angular `HttpClient` cancels on unsubscribe; review `fetch` usage.
