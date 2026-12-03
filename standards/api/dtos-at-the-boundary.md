+++
id = "PES-API-001"
name = "DTOs at the boundary; never expose persistence entities"
category = "api"
level = "recommended"
layer = "design"
summary = "Expose purpose-built request/response types, not database entities."
applies_to = ["api"]
version = "1.0.0"
tools = []
+++
## Rationale
Returning entities couples the public contract to the schema, leaks fields (password hashes, internal flags) and enables over-posting. DTOs let the schema and the contract evolve separately.

## Correct
```csharp
public sealed record OrderDto(int Id, string Customer, decimal Total);
app.MapGet("/orders/{id}", async (int id, Db db) =>
    await db.Orders.Where(o => o.Id == id).Select(o => new OrderDto(o.Id, o.Customer.Name, o.Total)).FirstOrDefaultAsync());
```

## Incorrect
```csharp
app.MapGet("/orders/{id}", (int id, Db db) => db.Orders.FindAsync(id));   // returns the entity
```

## Enforcement
Review; where an architecture check exists (ARCH-001) forbid endpoints referencing the persistence namespace.
