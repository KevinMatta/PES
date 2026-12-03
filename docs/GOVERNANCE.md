# PES governance: versions, new rules, releases

## Versions (SemVer)
PES tracks five versions per project in `.pes/pes.toml`: **PES** (CLI), **standards** (catalogue), **templates**, each **plugin**, and the **agent integration**.

| Bump | Meaning | Examples |
|---|---|---|
| MAJOR | Incompatible change: existing projects may fail or need migration | A standard becomes MANDATORY; a check gets stricter; a template layout changes |
| MINOR | New compatible capability | New RECOMMENDED/CONTEXTUAL standard; new stack; new command |
| PATCH | Compatible fix | Wording, false-positive fix, template dependency bump |

A standard has its own `version`. Promoting a standard to MANDATORY is a **major** change for that standard.
`pes update` compares the project's `standards.lock.toml` with the installed catalogue and shows added, changed, removed and breaking items before changing anything.

## What `pes update` will and will not do
- Shows impact first; `--apply` is required to change files.
- Runs only migration steps declared by the plugin (`plugins/<id>/migrations/*.toml`): `write_if_missing`, `replace` (exact text, skipped if the file was customised), `delete_if_contains`.
- Never rewrites `.pes/exceptions.toml`, ADRs, or application code; never re-applies templates.
- Regenerates agent instruction files (they are generated, never hand-edited).

## Adding or changing a standard (the 7 steps)
1. **Justification**: what recurring problem or risk does it address? Evidence from a real correction (`pes learn`).
2. **Classification**: MANDATORY / RECOMMENDED / CONTEXTUAL, and the Trust Pyramid layer that guarantees it (design > static > test > runtime > instructions).
3. **Impact evaluation**: run the new check over existing projects (`pes validate`, `pes adopt --baseline` on a sample). Record the false-positive rate. New rules start RECOMMENDED unless the false-positive rate is ~0.
4. **Enforcement**: an executable check in the relevant plugin(s) with a message and `fix` written for an agent. A MANDATORY standard without a check needs `manual_review_reason`.
5. **Rule test**: `plugins/<id>/tests/<check-id>/pass` and `fail` fixtures. `pes standards verify` fails without them for mandatory native checks.
6. **Documentation**: the standard file (rationale, correct/incorrect, enforcement), skill or instruction changes, README if user-visible.
7. **Publish**: bump versions, update `CHANGELOG.md`, run the full verification below, tag.

An agent's suggestion is never promoted to a global rule automatically; it goes through the steps above.

## Release checklist
```
cargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
pes standards verify
PES_E2E=1 cargo test -p pes-cli e2e -- --nocapture     # generates, builds, tests and validates every stack
```
Then: update `CHANGELOG.md`, bump `Cargo.toml` workspace version / `STANDARDS_VERSION` / plugin versions as the change requires, tag.

## Deprecating
A standard is removed in a MAJOR release after at least one MINOR release where it was marked deprecated in its front matter and excluded from new profiles. Plugins that change layout ship a migration.
