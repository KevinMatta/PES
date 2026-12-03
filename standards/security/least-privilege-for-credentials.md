+++
id = "PES-SEC-010"
name = "Least privilege for credentials and data access"
category = "security"
level = "recommended"
layer = "instructions"
summary = "Give each service account, token and database user only the permissions it needs."
applies_to = ["*"]
version = "1.0.0"
tools = []
references = ["https://cheatsheetseries.owasp.org/cheatsheets/Authorization_Cheat_Sheet.html"]
+++
## Rationale
Broad credentials turn a small bug into a full breach. An application database user should not own the schema, a CI token should not publish to production, and a read path should not hold write rights. Whoever adds a credential states the scope it needs and why.

## Correct
Application user: `SELECT/INSERT/UPDATE/DELETE` on its own tables; a separate migration user runs DDL. CI tokens are scoped per repository and per action.

## Incorrect
The app connects as `sa`/`postgres`, or one personal access token with full account scope is shared by every pipeline.

## Enforcement
Instructions and review; no generic automated check. Agents must not request or create broader credentials than the task needs.
