+++
id = "ACME-DB-001"
name = "Instants are stored and compared in UTC"
category = "database"
level = "mandatory"
layer = "static"
summary = "Never use the server's local time for data that reaches PostgreSQL."
applies_to = ["dotnet"]
version = "1.0.0"
tools = ["pes validate"]
exceptions = "documented"
+++
## Rationale
Npgsql refuses to write a local `DateTime` into `timestamptz`, and local time changes with the host.

## Correct
```csharp
var createdAt = timeProvider.GetUtcNow();
```

## Incorrect
```csharp
var createdAt = DateTime.Now;
```

## Enforcement
`pes validate` rejects `DateTime.Now` and `DateTimeOffset.Now` in `src/`.
