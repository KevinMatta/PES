+++
id = "PES-SEC-008"
name = "Rate limiting on public endpoints"
category = "security"
level = "recommended"
layer = "design"
summary = "Apply rate limits to unauthenticated and expensive endpoints."
applies_to = ["api"]
version = "1.0.0"
tools = ["ASP.NET Core AddRateLimiter"]
references = ["https://learn.microsoft.com/aspnet/core/performance/rate-limit"]
+++
## Rationale
Public endpoints (login, signup, search) invite brute force and resource exhaustion. A limiter is cheap to add at the start and hard to retrofit under attack. Size limits to the real traffic of the project; do not invent distributed infrastructure for a small service.

## Correct
```csharp
builder.Services.AddRateLimiter(o => o.AddFixedWindowLimiter("public", w =>
{ w.PermitLimit = 60; w.Window = TimeSpan.FromMinutes(1); }));
app.UseRateLimiter();
app.MapPost("/login", Login).RequireRateLimiting("public");
```

## Incorrect
A public `/login` endpoint with no limit of any kind.

## Enforcement
.NET: `file_contains` for `AddRateLimiter`. Other backends: review, or a reverse proxy limit.
