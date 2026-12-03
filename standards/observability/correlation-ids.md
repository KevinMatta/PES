+++
id = "PES-OBS-005"
name = "Correlation ids across logs and requests"
category = "observability"
level = "recommended"
layer = "runtime"
summary = "Tie every log entry and error response to a trace/correlation id propagated across calls."
applies_to = ["backend"]
version = "1.0.0"
tools = ["W3C Trace Context", "System.Diagnostics.Activity"]
references = ["https://www.w3.org/TR/trace-context/"]
+++
## Rationale
Diagnosing one request across logs, services and error reports needs a shared id. .NET creates an `Activity` per request following W3C Trace Context (`traceparent` header); logging scopes and problem details responses can include its trace id, so a user's error reference leads straight to the logs.

## Correct
Include `Activity.Current?.TraceId` in logs and error bodies; forward `traceparent` on outgoing HTTP calls (HttpClient does it automatically).

## Incorrect
Generating unrelated random ids at each layer, or no id in error responses.

## Enforcement
Runtime verification: send a request, check the id appears in the response and the logs.
