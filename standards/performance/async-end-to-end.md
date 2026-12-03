+++
id = "PES-PERF-001"
name = "Async end-to-end; never block on async"
category = "performance"
level = "mandatory"
layer = "static"
summary = "Await asynchronous calls all the way up; never use .Result, .Wait() or .GetAwaiter().GetResult()."
applies_to = ["dotnet"]
version = "1.0.0"
tools = ["forbid_pattern", "Roslyn CA1849", "VSTHRD002"]
references = ["https://learn.microsoft.com/aspnet/core/fundamentals/best-practices"]
exceptions = "none"
+++
## Rationale
Blocking a thread on a task causes thread-pool starvation under load and deadlocks in contexts with a synchronization context. Async must flow from the endpoint to the I/O call.

## Correct
```csharp
public async Task<Order?> GetAsync(int id, CancellationToken ct) =>
    await db.Orders.FindAsync([id], ct);
```

## Incorrect
```csharp
var order = repo.GetAsync(id).Result;
repo.SaveAsync(order).Wait();
repo.SaveAsync(order).GetAwaiter().GetResult();
```

## Enforcement
`forbid_pattern` in the dotnet plugin for `.Result`, `.Wait()` and `.GetAwaiter().GetResult()` under `src`. Roslyn CA1849 (call async methods in async methods) helps; the VSTHRD002 analyzer from Microsoft.VisualStudio.Threading.Analyzers covers synchronous waits. `Main` startup code is the only usual exception, already async in modern templates.
