+++
id = "PES-API-004"
name = "API versioning strategy"
category = "api"
level = "contextual"
layer = "design"
summary = "Choose and document a versioning scheme before the first external consumer depends on the API."
applies_to = ["api"]
version = "1.0.0"
tools = ["Asp.Versioning"]
+++
## Rationale
Applies once consumers outside your control exist. Without a scheme, a breaking change forces every client to move at once. Prefer additive changes (API-008) and introduce a new version only for real breaks.

## Correct
Version in the URL (`/v1/orders`) or a header, documented in the OpenAPI document; the `Asp.Versioning` packages implement either in ASP.NET Core.

## Incorrect
Silently changing a response shape under the same URL.

## Enforcement
Review; the version appears in the OpenAPI document (API-005).
