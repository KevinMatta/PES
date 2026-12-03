# OWASP Top 10 (2021) mapped to PES standards

Use as a coverage list. `pes standards show <ID>` for details. "Review" means no check covers it fully: you must look.

| OWASP category | PES standards | Review focus |
|---|---|---|
| A01 Broken Access Control | PES-SEC-005, PES-SEC-010, PES-SEC-006 | Per-object authorization, id tampering, missing checks on secondary paths, CSRF with cookie auth |
| A02 Cryptographic Failures | PES-SEC-001, PES-SEC-007 | Secrets in source, transport encryption, never invent crypto; use platform libraries; sensitive data at rest and in logs |
| A03 Injection | PES-SEC-004, PES-SEC-003, PES-SEC-012, PES-SEC-002 | SQL, command, template, HTML/script injection; every sink fed by untrusted data |
| A04 Insecure Design | PES-SEC-002, PES-ARCH-004 | Threat thinking in the spec (security section), abuse cases, trust boundaries, limits |
| A05 Security Misconfiguration | PES-SEC-007, PES-SEC-001 | HTTPS/HSTS, CORS, headers, debug settings and default credentials in non-dev |
| A06 Vulnerable and Outdated Components | PES-SEC-011, PES-DEP-001, PES-DEP-004 | Scan results, pinned versions, update automation |
| A07 Identification and Authentication Failures | PES-SEC-005, PES-SEC-008 | Session/token handling, brute-force throttling, password storage via platform identity libraries |
| A08 Software and Data Integrity Failures | PES-DEP-001, PES-QUAL-005, PES-SEC-012 | Lockfiles, pinned versions, unsafe deserialization, unsigned update paths |
| A09 Security Logging and Monitoring Failures | PES-SEC-009, PES-OBS-001, PES-OBS-004 | Security events logged, no secrets in logs, alerts exist |
| A10 Server-Side Request Forgery | none specific | Review: any outbound request built from user input; allow-list hosts, block internal ranges |

Notes
- The ids above exist in docs/standards-plan.md. Coverage in a given project depends on which plugins define checks; run `pes standards show <ID>` for the enforcement actually present.
- Categories A04 and A10 have no dedicated executable check: they are judgment work and belong in the spec's security section and in review.
- If a finding class recurs, convert it into a check via `pes learn "<problem>"` rather than listing it here.
