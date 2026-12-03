+++
id = "PES-API-007"
name = "Idempotency for retried unsafe operations"
category = "api"
level = "contextual"
layer = "design"
summary = "Let clients safely retry POST operations that create money or side effects, using an idempotency key."
applies_to = ["api"]
version = "1.0.0"
tools = []
+++
## Rationale
Networks fail after the server acted but before the client heard. A blind retry then double-charges or duplicates. Applies to operations where duplication is costly (payments, orders, emails).

## Correct
The client sends `Idempotency-Key: <uuid>`; the server stores the key with the result and returns the stored result on repeats.

## Incorrect
A retrying client posting to `/payments` twice and creating two charges.

## Enforcement
Review and a test that replays the same request twice.
