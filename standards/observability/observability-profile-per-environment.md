+++
id = "PES-OBS-006"
name = "Observability profile chosen per environment"
category = "observability"
level = "recommended"
layer = "instructions"
summary = "Choose the level of observability for the project and each environment, and write it down."
applies_to = ["*"]
version = "1.0.0"
tools = []
+++
## Rationale
Observability costs effort and money; the right amount depends on size and risk. A prototype needs structured logs; a production multi-service system needs health checks, tracing and error monitoring. Record the choice in the README or an ADR so agents neither gold-plate nor skip it.

## Correct
A README line: "Logs: structured to stdout. Health: /health/ready. Tracing: off until a second service exists."

## Incorrect
A telemetry stack nobody reads, or production with no way to see failures.

## Enforcement
Instructions and review; revisit when the architecture profile changes.
