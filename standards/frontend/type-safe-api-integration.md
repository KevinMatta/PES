+++
id = "PES-FE-006"
name = "Type-safe API integration"
category = "frontend"
level = "recommended"
layer = "design"
summary = "Generate API types or clients from the OpenAPI contract instead of writing them by hand."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["openapi-typescript", "NSwag"]
+++
## Rationale
Hand-written DTO interfaces drift from the backend and fail at runtime. Generating types from the OpenAPI document (API-005) turns contract changes into compile errors.

## Correct
A `npm run api:generate` script produces `api.d.ts` from the backend's OpenAPI document; services use those types.

## Incorrect
`http.get<any>('/api/orders')`, or interfaces copied by hand.

## Enforcement
`@typescript-eslint/no-explicit-any` and review that generation is wired into the build.
