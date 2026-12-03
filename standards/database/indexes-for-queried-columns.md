+++
id = "PES-DB-003"
name = "Indexes for queried columns"
category = "database"
level = "recommended"
layer = "design"
summary = "Index columns used for filtering, joining and sorting on tables that will grow."
applies_to = ["database"]
version = "1.0.0"
tools = ["EF Core HasIndex"]
+++
## Rationale
Without an index, queries degrade linearly with table size. Foreign keys and frequent filters need indexes; every index slows writes, so add them for known queries and verify with the execution plan (PERF-007).

## Correct
```csharp
e.HasIndex(o => new { o.CustomerId, o.CreatedAt });
```

## Incorrect
Filtering a million-row table by an unindexed `Email` column on every login.

## Enforcement
Review and query plans for hot paths.
