## Execution protocol (every task)
1. Identify the task and its type (feature, bug, refactor, migration, debt). Features need a spec: `pes spec feature "<title>"`.
2. Get only the context you need: `pes context "<task>"`, then read those files. Do not read the whole repo.
3. Look up applicable standards: `pes standards show <ID>` (on demand, not upfront).
4. Read the existing code and follow its conventions before changing them.
5. Plan briefly, then implement the smallest change that solves the problem.
6. Validate: `pes validate --phase fast` while working; `pes validate` before finishing.
7. Review your own diff for unrelated changes, dead code and missing tests.
8. Report with evidence: command output, test results, files changed. Never claim done on self-assessment.

Rules: a correction you receive becomes a check, not a longer instruction (`pes learn`). If a standard blocks you, record an exception with a reason instead of working around it.
