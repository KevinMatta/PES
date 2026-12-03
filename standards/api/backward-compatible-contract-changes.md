+++
id = "PES-API-008"
name = "Backward-compatible contract changes"
category = "api"
level = "contextual"
layer = "test"
summary = "Do not remove or change existing fields or semantics; compare the OpenAPI document against the last release."
applies_to = ["api"]
version = "1.0.0"
tools = ["OpenAPI diff tool"]
+++
## Rationale
Applies once consumers exist. Additive changes (new optional fields, new endpoints) are safe; removing, renaming, tightening types or changing meaning breaks clients. Follow API-004 when a break is unavoidable.

## Correct
Add `nickname` as an optional field; keep `name` populated.

## Incorrect
Renaming `name` to `fullName` in place.

## Enforcement
A CI step diffing the generated OpenAPI document (API-005) against the released one with an OpenAPI diff tool, failing on breaking changes.
