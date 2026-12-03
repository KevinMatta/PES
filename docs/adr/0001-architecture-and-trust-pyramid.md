# 1. PES architecture and Trust Pyramid alignment

Status: Accepted · Date: 2026-12-02

## Context

PES must start, validate, update and audit projects under consistent engineering standards, for any AI agent
and several ecosystems. The design follows the "inverse trust pyramid" described in Lauren Tan's AI Engineer CODE
2026 talk *All Code Is Slop (Except Mine)* (transcript read directly): most of the weight sits in deterministic
layers; prose is the smallest layer and is reserved for judgment.

## Decisions

1. **Rust workspace, single binary** (`pes`): no runtime, cross-platform, fast startup. Crates keep strict
   boundaries: `core` ← `standards`/`plugin` ← `runner`/`generate`/`agents`/`context`/`migrate` ← `cli`.
2. **Plugins are declarative packs** (manifest, templates, `checks.toml`, instruction fragments, rule fixtures),
   embedded in the binary; `PES_HOME` swaps in a checkout for authoring. No dynamic loading.
3. **Standards are Markdown with TOML front matter**. A MANDATORY standard must have an executable check or an
   explicit `manual_review_reason`; native checks guarding mandatory standards must ship pass/fail fixtures.
4. **Enforcement runs real tools** (dotnet analyzers, ESLint, tsc, test runners, `npm audit`) and normalises their
   result; native checks cover what no tool does (secrets, forbidden patterns, file/size rules, instruction sync).
5. **One canonical instruction source**, rendered to `AGENTS.md` (portable base) and thin adapters (`CLAUDE.md`
   importing AGENTS.md, Cursor rule, Copilot file). Skills use the open Agent Skills format.
6. **Corrections become checks** (`pes learn`): design elimination > lint rule > test > verification > prose.
   Check messages are written as instructions to an agent ("fix the root cause, not the symptom").
7. **Versioned projects**: `.pes/pes.toml` + `.pes/standards.lock.toml`; `pes update` shows impact first, never
   rewrites exceptions or architectural decisions, and only applies guarded migration steps.
8. **Metrics are measurements only**: PES stores what a caller provides and prints `n/a` otherwise.

## Lessons taken from the talk (and where they live)

| Lesson | Where in PES |
|---|---|
| Ban constructs that need nuance (e.g. `useEffect`) instead of documenting them | `forbid_pattern` / lint bans in plugins |
| Boundaries via dependency analysis + lint, directory-based context | ARCH-001/002/006 checks, feature-folder and module templates |
| Comments are unenforceable; put guidance in lint diagnostics | DOC-006, `message`/`fix` on every check |
| Every correction becomes a deterministic check or eliminates the problem | GOV-006, `pes learn`, continuous-improvement skill |
| Agents verify by running the app; review looks at proof artifacts | AI-006, verification protocol, skills |
| Prose is for judgment only | AI-003, compact AGENTS.md (AI-002 enforced at 150 lines) |

## Consequences

Adding an ecosystem means adding a plugin directory, not changing the engine. Tool output formats are an
integration risk; they are isolated per plugin and covered by generation tests that build real projects.
