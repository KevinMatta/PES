+++
id = "PES-AI-003"
name = "Anything enforceable is code, not prose"
category = "ai-agents"
level = "recommended"
layer = "instructions"
summary = "If a rule can be checked mechanically, write a check or change the design; reserve instructions for judgment calls."
applies_to = ["*"]
version = "1.0.0"
tools = ["checks.toml", "analyzers", "linters"]
+++
## Rationale
Instructions are probabilistic: an agent may miss or misapply them. Code is deterministic. Every correction becomes a deterministic check or a design that eliminates the problem (GOV-006); what remains in prose are decisions that need judgment, such as naming, trade-offs and when to deviate.

## Correct
"No `Console.WriteLine`" becomes a forbid check with a fix message; "use IHttpClientFactory" becomes an analyzer setting.

## Incorrect
A growing list of "never do X" lines in AGENTS.md that no tool verifies.

## Enforcement
Review of instruction changes: when adding a rule, ask whether it can be a check first.
