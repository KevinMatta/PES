+++
id = "PES-SEC-007"
name = "Secure configuration: HTTPS/HSTS, restrictive CORS, security headers"
category = "security"
level = "mandatory"
layer = "static"
summary = "Serve over HTTPS with HSTS, allow only named CORS origins, and send baseline security headers."
applies_to = ["api", "frontend"]
version = "1.0.0"
tools = ["UseHttpsRedirection", "UseHsts", "AddCors", "forbid_pattern"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/HTTP_Headers_Cheat_Sheet.html", "https://learn.microsoft.com/aspnet/core/security/enforcing-ssl"]
exceptions = "none"
+++
## Rationale
Insecure transport and permissive cross-origin rules are configuration defects found in every scan. Bake the secure setting into the scaffold so projects start correct, and keep the allow-list explicit.

## Correct
```csharp
app.UseHttpsRedirection();
if (!app.Environment.IsDevelopment()) app.UseHsts();
builder.Services.AddCors(o => o.AddPolicy("web",
    p => p.WithOrigins("https://app.example.com").WithMethods("GET", "POST")));
```
Send `X-Content-Type-Options: nosniff`, a `Content-Security-Policy`, and `Referrer-Policy` from the API or the static host.

## Incorrect
```csharp
builder.Services.AddCors(o => o.AddDefaultPolicy(p => p.AllowAnyOrigin().AllowAnyHeader().AllowAnyMethod()));
```

## Enforcement
.NET: `file_contains` for `UseHttpsRedirection`/`UseHsts` and `forbid_pattern` for `AllowAnyOrigin`. Frontend: security headers are configured in the host or reverse proxy config and checked for presence there.
