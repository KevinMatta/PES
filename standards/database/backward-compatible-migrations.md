+++
id = "PES-DB-005"
name = "Backward-compatible migrations (expand/contract)"
category = "database"
level = "recommended"
layer = "design"
summary = "Change schemas in expand then contract steps so old and new code both work during deployment."
applies_to = ["database"]
version = "1.0.0"
tools = []
+++
## Rationale
During a rolling deploy two versions of the application run against one database. A rename or drop that the old version cannot handle causes an outage. Applies when you deploy without downtime.

## Correct
Rename a column in three releases: add the new column and write both, migrate readers and backfill, then drop the old one.

## Incorrect
A single migration that renames `Name` to `FullName` while the previous release is still serving traffic.

## Enforcement
Review of migrations; destructive operations (drop, rename) require an explicit note in the change.
