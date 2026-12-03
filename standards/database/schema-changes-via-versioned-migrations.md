+++
id = "PES-DB-001"
name = "Schema changes via versioned migrations"
category = "database"
level = "mandatory"
layer = "design"
summary = "Every schema change is a versioned, reviewed, committed migration; never edit a database by hand."
applies_to = ["database"]
version = "1.0.0"
tools = ["EF Core migrations"]
references = ["https://learn.microsoft.com/ef/core/managing-schemas/migrations/"]
exceptions = "none"
manual_review_reason = "Without an ORM migrations folder there is nothing generic to inspect; review confirms schema changes are migration files."
+++
## Rationale
Migrations make schema history reproducible: any environment can be rebuilt, and changes are reviewed like code. Hand-applied changes cause drift between environments.

## Correct
```sh
dotnet ef migrations add AddOrderStatus
dotnet ef migrations script --idempotent -o deploy.sql
```
Migration files are committed; production applies a reviewed script or bundle.

## Incorrect
```csharp
await db.Database.EnsureCreatedAsync();   // bypasses migrations
```
Running `ALTER TABLE` directly on a shared database.

## Enforcement
By review of the diff: any model change comes with a migration in the same change. For EF Core projects a check may require a `Migrations` folder; non-EF stacks use their tool's equivalent (Flyway-style versioned scripts). See DB-005 for safe rollout.
