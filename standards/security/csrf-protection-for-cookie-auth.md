+++
id = "PES-SEC-006"
name = "CSRF protection when using cookie auth"
category = "security"
level = "contextual"
layer = "design"
summary = "When the browser sends credentials automatically (cookies), protect state-changing requests against CSRF."
applies_to = ["*"]
version = "1.0.0"
tools = ["ASP.NET Core antiforgery", "Angular XSRF support"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/Cross-Site_Request_Forgery_Prevention_Cheat_Sheet.html"]
+++
## Rationale
Cookies are attached by the browser to cross-site requests, so a malicious page can trigger actions as the user. Applies only when cookie authentication is used; APIs authenticated with an explicit `Authorization` header are not CSRF-prone.

## Correct
```csharp
builder.Services.AddAntiforgery();
app.UseAntiforgery();   // after authentication/authorization middleware
```
Set auth cookies `HttpOnly`, `Secure` and `SameSite=Lax` or `Strict`. Angular's `HttpClient` can echo an XSRF token header (`withXsrfConfiguration`).

## Incorrect
Cookie-authenticated `POST`/`DELETE` endpoints with `SameSite=None` and no anti-forgery token.

## Enforcement
Review when the project uses cookie auth; no generic automated check.
