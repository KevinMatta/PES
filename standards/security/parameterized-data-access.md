+++
id = "PES-SEC-004"
name = "Parameterized data access, no string-built SQL"
category = "security"
level = "mandatory"
layer = "static"
summary = "Pass values to SQL as parameters; never concatenate or interpolate them into query text."
applies_to = ["dotnet", "database", "python"]
version = "1.0.0"
tools = ["Roslyn CA2100", "forbid_pattern"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/SQL_Injection_Prevention_Cheat_Sheet.html"]
exceptions = "none"
+++
## Rationale
String-built SQL is the classic injection vector. LINQ and parameterized APIs make it unnecessary, so the only safe rule is to ban it.

## Correct
```csharp
var users = await db.Users.Where(u => u.Email == email).ToListAsync(ct);
var raw = await db.Users.FromSql($"SELECT * FROM Users WHERE Email = {email}").ToListAsync(ct);
await db.Database.ExecuteSqlInterpolatedAsync($"DELETE FROM Logs WHERE Id = {id}", ct);
```
`FromSql`, `FromSqlInterpolated` and `ExecuteSqlInterpolated` turn interpolated values into parameters.

## Incorrect
```csharp
db.Users.FromSqlRaw("SELECT * FROM Users WHERE Email = '" + email + "'");
db.Database.ExecuteSqlRaw($"DELETE FROM Logs WHERE Id = {id}");   // interpolation into Raw
```

## Enforcement
.NET: `forbid_pattern` on `FromSqlRaw`/`ExecuteSqlRaw` with interpolation or concatenation; Roslyn CA2100 flags SQL built from strings in ADO.NET commands.
