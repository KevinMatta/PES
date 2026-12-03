+++
id = "PES-SEC-005"
name = "Authentication and authorization explicit on every endpoint"
category = "security"
level = "mandatory"
layer = "design"
summary = "Deny by default with a fallback authorization policy; public endpoints opt out explicitly."
applies_to = ["api"]
version = "1.0.0"
tools = ["ASP.NET Core FallbackPolicy", "AllowAnonymous"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html"]
exceptions = "none"
+++
## Rationale
Forgetting an attribute must not expose an endpoint. A deny-by-default policy makes the safe state the default and turns each public endpoint into a visible, reviewable decision. Authorize on the server for every request, including object-level ownership checks.

## Correct
```csharp
builder.Services.AddAuthorization(o =>
    o.FallbackPolicy = new AuthorizationPolicyBuilder().RequireAuthenticatedUser().Build());

app.MapGet("/health/live", () => Results.Ok()).AllowAnonymous();   // explicit opt-out
app.MapGet("/orders/{id}", GetOrder);                              // protected by default
```

## Incorrect
```csharp
app.MapDelete("/orders/{id}", DeleteOrder);   // no policy configured anywhere
```

## Enforcement
Dotnet checks verify the fallback policy is configured (config-presence). Coverage for non-.NET backends is by review: confirm a deny-by-default mechanism exists and every public route is listed.
