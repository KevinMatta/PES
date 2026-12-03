+++
id = "PES-DB-002"
name = "Referential integrity and constraints in the schema"
category = "database"
level = "recommended"
layer = "design"
summary = "Enforce keys, foreign keys, uniqueness, nullability and lengths in the database, not only in code."
applies_to = ["database"]
version = "1.0.0"
tools = ["EF Core model configuration"]
+++
## Rationale
Application code has bugs and more than one writer; the database is the last line of defense. Constraints document intent and guarantee invariants.

## Correct
```csharp
b.Entity<Order>(e =>
{
    e.Property(o => o.Reference).HasMaxLength(40).IsRequired();
    e.HasIndex(o => o.Reference).IsUnique();
    e.HasOne(o => o.Customer).WithMany(c => c.Orders).HasForeignKey(o => o.CustomerId).IsRequired();
});
```

## Incorrect
Relying on code to keep references valid, with nullable columns everywhere and no foreign keys.

## Enforcement
Review of the model and migrations.
