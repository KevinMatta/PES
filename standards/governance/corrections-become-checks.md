+++
id = "PES-GOV-006"
name = "Corrections become checks (learning loop)"
category = "governance"
level = "recommended"
layer = "instructions"
summary = "When a mistake is corrected, add a deterministic check or change the design so it cannot recur; use prose only for judgment calls."
applies_to = ["*"]
version = "1.0.0"
tools = ["checks.toml", "pes validate"]
+++
## Rationale
Telling an agent the same correction twice means the system failed to learn. Each correction should end as a check (forbid_pattern, config check, test, analyzer), or as a design that makes the error impossible (for example a template default). Instructions are for judgment calls that code cannot express. This is how the standards catalogue improves over time (AI-003).

## Correct
Reviewer finds `.Result` in a handler: add the pattern to the forbid check (PERF-001) with a fixture and a message saying what to use instead.

## Incorrect
Adding "never use .Result" to AGENTS.md after the third occurrence and hoping it is read.

## Enforcement
Review practice: every correction in a pull request names the check or design change that follows from it, or states why it is a judgment call.
