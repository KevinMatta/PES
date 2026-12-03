---
name: security-audit
description: Use when reviewing or building code that handles untrusted input, authentication, authorization, secrets, personal data or external integrations, or when asked for a security review. Judgment layer on top of PES security checks.
---

# Security audit

Mechanical rules (secrets, dangerous constructs, dependency scans) are checks. Your job is the part checks cannot see: trust boundaries, authorization logic, abuse cases.

## Procedure
1. **Run the checks first.** `pes validate` (add `--phase fast` while iterating). `pes audit <scope>` for a broader scan of a module or repo. Treat their failures as findings; do not re-report them in prose.
2. **Map the attack surface.** `pes map` for endpoints, components and modules; `pes context "<task>"` for the code. List entry points: HTTP routes, message consumers, file/CLI input, webhooks, UI inputs.
3. **Trace untrusted data** from each entry point to every sink (query, file path, command, HTML, deserializer, redirect, outbound request). Check validation at the boundary (`pes standards show PES-SEC-002`), parameterized queries (`PES-SEC-004`), output encoding (`PES-SEC-003`), no dynamic evaluation (`PES-SEC-012`).
4. **Authorization, per object.** Each endpoint states authentication and authorization (`PES-SEC-005`). Then ask: can user A read or change user B's resource by changing an id? Are checks server-side and on every code path, including bulk and background paths?
5. **Secrets and config.** None in source or logs (`PES-SEC-001`); HTTPS, restrictive CORS, security headers (`PES-SEC-007`); CSRF protection when cookies authenticate (`PES-SEC-006`); least privilege for credentials and database roles (`PES-SEC-010`).
6. **Abuse and resilience.** Rate limits on public endpoints (`PES-SEC-008`); audit trail for sensitive actions (`PES-SEC-009`); error responses leak no internals.
7. **Supply chain.** Vulnerability scan result (`PES-SEC-011`); new dependencies justified and pinned (`PES-DEP-001`).
8. **Walk the category list** in `references/owasp-checklist.md` for anything not yet covered.
9. **Report findings with proof.** For each: location, impact, a concrete exploit path or failing test, severity, fix. If you cannot demonstrate it, label it "suspected".
10. **Fix and lock in.** Write a failing test that reproduces the issue, fix, see it pass. For a recurring class, propose a check (`pes learn "<problem>"`).

## Judgment checks
- What can an authenticated but unprivileged user do that they should not?
- What happens if this input is huge, malformed, repeated or concurrent?
- Does any log line, error or response reveal secrets or personal data?

## Verify
`pes validate` clean, regression tests for each fixed finding, scan commands re-run.

## Report
Findings table (severity, location, impact, status), checks and commands run with results, areas not examined.
