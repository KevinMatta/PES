+++
id = "PES-AI-002"
name = "AGENTS.md stays compact"
category = "ai-agents"
level = "mandatory"
layer = "static"
summary = "Keep AGENTS.md short: commands, layout and non-obvious conventions, with links instead of copied rules."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes core check"]
exceptions = "none"
+++
## Rationale
Long instruction files are skimmed or truncated, and the important lines get lost. Context is a budget. Keep only what an agent cannot discover itself, and move depth into on-demand skills (AI-004) and linked documents.

## Correct
Build/test commands, the directory layout in a few lines, and links to standards and ADRs.

## Incorrect
Pasting entire standards, style guides or architecture essays into AGENTS.md.

## Enforcement
The core plugin checks the size of the generated AGENTS.md against the limit and fails when exceeded. Fix by moving content to a skill or doc and linking it.
