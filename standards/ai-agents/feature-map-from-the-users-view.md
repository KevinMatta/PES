+++
id = "PES-AI-007"
name = "Keep a feature map from the user's view"
category = "ai-agents"
level = "mandatory"
layer = "test"
summary = "Each user journey is a runnable flow in flows/; FEATURES.md is generated from them."
applies_to = ["react", "angular", "dotnet"]
exceptions = "none"
version = "1.0.0"
tools = ["pes flow", "FEATURES.md"]
+++
## Rationale
A short map saves the context an agent would spend finding a feature, and gives it the same words the user uses. A map written by hand goes stale; one generated from journeys that run does not.

## Correct
```
user: Be told that a blank title is not accepted
code: src/features/tasks
route: /tasks

fill Title "   "
click "Add task"
expect "Title is required."
```
Run with `pes flow run`, regenerate the map with `pes flow map`. Cover the failures a user can hit, not only success.

## Incorrect
Editing `FEATURES.md` by hand, or adding a page or endpoint with no flow.

## Enforcement
Checks `react.feature-map`, `angular.feature-map`, `dotnet.feature-map`: every page or endpoint file belongs to a flow and the map matches the flows. Running the flows needs the app up, so it is part of verification, not of `pes validate`.
