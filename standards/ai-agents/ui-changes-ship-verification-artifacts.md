+++
id = "PES-AI-006"
name = "UI changes ship verification artifacts"
category = "ai-agents"
level = "contextual"
layer = "runtime"
summary = "Changes that alter the UI include screenshots or a recording showing the result."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["browser automation", "screenshots"]
+++
## Rationale
Type checks and unit tests do not show whether a screen looks or behaves right. A screenshot (or short recording) of the changed state, at relevant viewport sizes, gives the reviewer evidence and catches regressions an agent cannot see in code. Applies to visible UI changes only.

## Correct
The change description includes before/after screenshots of the changed screen and its error or empty state.

## Incorrect
"Updated the layout" with no evidence it renders.

## Enforcement
Review of the change description; the artifacts are the evidence required by AI-001 for UI work.
