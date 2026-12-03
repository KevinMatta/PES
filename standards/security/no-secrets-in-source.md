+++
id = "PES-SEC-001"
name = "No secrets in source"
category = "security"
level = "mandatory"
layer = "static"
summary = "Never commit passwords, API keys, tokens or private keys; load them from the environment or a secret store."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes no_secrets check", "dotnet user-secrets"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/Secrets_Management_Cheat_Sheet.html"]
exceptions = "none"
+++
## Rationale
A secret in version control is leaked for good: history, forks and CI logs keep it even after deletion. Secure projects are secure from the scaffold, so the template ships with configuration that reads secrets from outside the repository and a `.gitignore` that excludes local secret files.

## Correct
```csharp
var key = builder.Configuration["Payments:ApiKey"]
    ?? throw new InvalidOperationException("Payments:ApiKey is not configured");
```
Local development uses `dotnet user-secrets` or an untracked `.env`; deployed environments inject values via environment variables or a secret manager.

## Incorrect
```csharp
var key = "sk_live_51H8xExampleExampleExample";
```
```json
{ "ConnectionStrings": { "Default": "Server=db;User Id=sa;Password=P@ssw0rd!" } }
```

## Enforcement
The core plugin runs the `no_secrets` check over the tree on every `pes validate`. If a secret was ever committed, rotate it; removing it from the tree is not enough.
