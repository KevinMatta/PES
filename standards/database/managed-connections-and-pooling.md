+++
id = "PES-DB-006"
name = "Managed connections and pooling"
category = "database"
level = "recommended"
layer = "design"
summary = "Use the framework's connection management and pooling; open late, close early, never hold connections open."
applies_to = ["database"]
version = "1.0.0"
tools = ["AddDbContext", "AddDbContextPool"]
+++
## Rationale
Connections are scarce. Dependency-injected, scoped `DbContext` instances let the provider's pool reuse connections. Long-lived or static contexts exhaust pools and are not thread-safe.

## Correct
```csharp
builder.Services.AddDbContext<AppDb>(o => o.UseNpgsql(cs));   // scoped per request
```
Set pool limits (for example `Maximum Pool Size`) deliberately in the connection string when the defaults do not fit.

## Incorrect
```csharp
static readonly AppDb Db = new AppDb();   // shared across requests
```

## Enforcement
Review; `forbid_pattern` for `new AppDb(` outside composition and tests where configured.
