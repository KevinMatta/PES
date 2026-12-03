+++
id = "PES-DB-004"
name = "Explicit transaction boundaries"
category = "database"
level = "recommended"
layer = "design"
summary = "Group operations that must succeed or fail together in one explicit transaction, kept short."
applies_to = ["database"]
version = "1.0.0"
tools = ["EF Core SaveChanges", "BeginTransactionAsync"]
+++
## Rationale
Partial writes corrupt data. A single `SaveChanges` call is already atomic; use an explicit transaction only when several saves or external SQL must be atomic. Keep them short and never hold one across a network call to another service.

## Correct
```csharp
await using var tx = await db.Database.BeginTransactionAsync(ct);
await debit(ct); await credit(ct);
await tx.CommitAsync(ct);
```

## Incorrect
Two separate `SaveChanges` calls for a transfer, with a crash possible between them.

## Enforcement
Review; integration tests for failure paths.
