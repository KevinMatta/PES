+++
id = "PES-PERF-003"
name = "Avoid N+1 queries"
category = "performance"
level = "recommended"
layer = "instructions"
summary = "Load related data in one query via joins, Include or projection, not in a loop."
applies_to = ["database"]
version = "1.0.0"
tools = ["EF Core Include", "AsSplitQuery"]
+++
## Rationale
A query per row multiplies latency and database load as data grows. It is invisible with 5 rows and ruinous with 5000.

## Correct
```csharp
var orders = await db.Orders
    .Select(o => new OrderDto(o.Id, o.Customer.Name, o.Lines.Count))
    .ToListAsync(ct);
```

## Incorrect
```csharp
foreach (var o in await db.Orders.ToListAsync(ct))
    o.Customer = await db.Customers.FindAsync(o.CustomerId);   // one query per order
```

## Enforcement
Instructions and review; a test asserting query counts is the strongest guard for hot paths.
