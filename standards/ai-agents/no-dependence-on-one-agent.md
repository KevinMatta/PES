+++
id = "PES-AI-005"
name = "No critical standard depends on one agent's features"
category = "ai-agents"
level = "recommended"
layer = "instructions"
summary = "Critical rules are enforced by tools any agent runs, not by features specific to one agent product."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes validate", "CI"]
+++
## Rationale
Agents and their hooks, memory and plugin systems change quickly and differ between vendors. A safeguard that only exists as one tool's hook disappears when the team switches agents. Put critical enforcement in the repository and CI; vendor features may add convenience on top.

## Correct
The gate is `pes validate` in CI; an agent hook that runs it earlier is optional help.

## Incorrect
A rule whose only enforcement is a settings entry in one agent's configuration.

## Enforcement
Review: for each critical rule, name the mechanism that works without a specific agent.
