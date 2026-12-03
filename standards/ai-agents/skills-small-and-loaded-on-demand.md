+++
id = "PES-AI-004"
name = "Skills are small and loaded on demand"
category = "ai-agents"
level = "recommended"
layer = "instructions"
summary = "Package procedures as small single-purpose skills loaded when needed, not as always-on instructions."
applies_to = ["*"]
version = "1.0.0"
tools = ["Agent Skills format"]
+++
## Rationale
Always-loaded text consumes context on every task. A skill has a short description saying when to use it and loads its body only when relevant. One responsibility per skill keeps descriptions precise and triggers reliable.

## Correct
A skill "add-migration" with a trigger description and a short step list, referencing files on demand.

## Incorrect
One giant skill covering every workflow, or the same procedure repeated in AGENTS.md.

## Enforcement
Review; skills follow the content guide limits (description length, body size).
