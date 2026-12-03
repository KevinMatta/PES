+++
id = "PES-SEC-009"
name = "Audit logging of security-relevant actions"
category = "security"
level = "contextual"
layer = "design"
summary = "Record who did what and when for sign-ins, permission changes and sensitive data access, without logging secrets."
applies_to = ["api"]
version = "1.0.0"
tools = ["Microsoft.Extensions.Logging"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/Logging_Cheat_Sheet.html"]
+++
## Rationale
When the system handles accounts, money or personal data, you must reconstruct incidents afterwards. Audit events are structured, append-only and separate from debug logs. Never write passwords, tokens or full personal data into them.

## Correct
```csharp
logger.LogInformation("AuditEvent {Action} by {UserId} on {Resource} result {Result}",
    "RoleChanged", userId, resourceId, "Success");
```

## Incorrect
```csharp
logger.LogInformation($"User {email} logged in with password {password}");
```

## Enforcement
Review. Applies only when the project has authentication or sensitive data; builds on OBS-001 structured logging.
