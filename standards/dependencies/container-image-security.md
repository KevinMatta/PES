+++
id = "PES-DEP-005"
name = "Container image security"
category = "dependencies"
level = "contextual"
layer = "static"
summary = "Build minimal, pinned, non-root container images and scan them."
applies_to = ["*"]
version = "1.0.0"
tools = ["hadolint", "trivy"]
references = ["https://cheatsheetseries.owasp.org/cheatsheets/Docker_Security_Cheat_Sheet.html"]
+++
## Rationale
Applies only when the project ships a container. Large images and root processes widen the attack surface; floating tags make builds non-reproducible.

## Correct
```dockerfile
FROM mcr.microsoft.com/dotnet/aspnet:10.0 AS final
COPY --from=build /app/publish .
USER app
ENTRYPOINT ["dotnet", "Api.dll"]
```
Use multi-stage builds, a specific tag (or digest), and no secrets in layers.

## Incorrect
```dockerfile
FROM ubuntu:latest
USER root
COPY .env /app/.env
```

## Enforcement
`forbid_pattern` for `:latest` in Dockerfiles; optionally `hadolint` and `trivy image` as full-phase commands.
