+++
id = "PES-AI-001"
name = "Agent execution protocol; completion requires verifiable evidence"
category = "ai-agents"
level = "mandatory"
layer = "instructions"
summary = "An agent may declare work done only after running the gates and showing their output."
applies_to = ["*"]
version = "1.0.0"
tools = ["pes validate"]
exceptions = "none"
manual_review_reason = "The protocol lives in AGENTS.md and governs agent behavior; the evidence is the pes validate output, which a reviewer reads."
+++
## Rationale
Agents tend to report success from intent rather than from results. Requiring evidence (build, test and validation output) turns "done" into something verifiable. Agents also work independently of any one tool (AI-005).

## Correct
Before finishing: run `pes validate --phase fast`, then the project's build and test commands; report the results, and any failures with their cause.

## Incorrect
"Implemented and should work", with no command output, or claiming success while a check is failing.

## Enforcement
Reviewers require the validation output in the change description. Mandatory checks themselves run in CI (GOV-004), so a false claim is caught there.
