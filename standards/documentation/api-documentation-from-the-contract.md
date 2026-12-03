+++
id = "PES-DOC-004"
name = "API documentation generated from the contract"
category = "documentation"
level = "recommended"
layer = "design"
summary = "Publish API reference documentation generated from the OpenAPI document, not written by hand."
applies_to = ["api"]
version = "1.0.0"
tools = ["OpenAPI document"]
+++
## Rationale
Reference docs that are separate from the code drift. Derive them from the contract (API-005) and add summaries and examples through annotations; prose docs cover concepts and workflows only.

## Correct
Endpoint summaries, parameter descriptions and example payloads live next to the endpoint code and appear in the generated document.

## Incorrect
A wiki page listing endpoints, updated "when someone remembers".

## Enforcement
Review; relies on API-005 being met.
