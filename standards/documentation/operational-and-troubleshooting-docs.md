+++
id = "PES-DOC-005"
name = "Operational and troubleshooting docs"
category = "documentation"
level = "contextual"
layer = "instructions"
summary = "Document how to deploy, configure, monitor and recover a system that runs in production."
applies_to = ["*"]
version = "1.0.0"
tools = []
+++
## Rationale
Applies once the system is operated by someone other than its author. A short runbook covering configuration keys, deployment, health checks, common failures and rollback saves hours during an incident. Size it to the system.

## Correct
`docs/operations.md`: required settings, how to roll back a release, what `/health/ready` failing means.

## Incorrect
Knowledge that exists only in one person's head.

## Enforcement
Review.
