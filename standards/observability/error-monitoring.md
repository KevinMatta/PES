+++
id = "PES-OBS-004"
name = "Error monitoring"
category = "observability"
level = "contextual"
layer = "runtime"
summary = "Capture unhandled errors from deployed applications in a monitoring service with alerting."
applies_to = ["*"]
version = "1.0.0"
tools = ["Angular ErrorHandler", "UseExceptionHandler"]
+++
## Rationale
Applies once real users depend on the system. Errors that only appear in a user's browser or a night-time job go unnoticed without a collector. Handle them in one global place: ASP.NET Core's exception handler for the server, Angular's `ErrorHandler` for the client. Scrub personal data before sending.

## Correct
A global handler forwards the error with release version and correlation id (OBS-005) to the monitoring service.

## Incorrect
`catch (Exception) { }` and relying on users to report failures.

## Enforcement
Review and runtime verification that a test error reaches the monitor.
