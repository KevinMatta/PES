+++
id = "PES-AI-007"
name = "Keep a feature map from the user's view"
category = "ai-agents"
level = "recommended"
layer = "test"
summary = "List what users can do, where it lives and how to check it, so agents do not search the whole repository."
applies_to = ["frontend"]
version = "1.0.0"
tools = ["FEATURES.md"]
+++
## Rationale
A short map saves the context an agent would spend finding a feature, and gives it the same words the user uses.

## Enforcement
React: check `react.feature-map` and the generated test that every feature folder is listed.
