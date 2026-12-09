# PES — Personal Engineering System

Agent-agnostic engineering standards, project generation and enforcement. One binary (`pes`), written in Rust.

Quality should not depend on an agent remembering to read a file. PES follows the **trust pyramid**: make mistakes
hard to express (architecture and templates), enforce what can be enforced (analyzers, lint, dependency rules, tests),
verify behaviour, and keep prose instructions for judgment calls only.

## Install

```
cargo install --path crates/pes-cli     # installs `pes`
pes doctor                              # checks dotnet / node / npm etc.
```
Needs Rust to build. Generated projects need their own toolchains: .NET 10 SDK, Node 24, uv (Python), Rust, depending on the stack (`pes doctor`).

## Commands

| Command | What it does |
|---|---|
| `pes create --stack <s> --name <n>` | Generate a project (stacks: `pes info stacks`; profiles: `pes info profiles`). `--verify` builds, tests and validates it. |
| `pes validate [--phase fast\|full] [--scope <path>] [--all]` | Run real checks; report errors, warnings, standards passed/failed, exemptions and fixes. Exit 1 on failure. |
| `pes audit [<scope>] [--category <c>]` | Scoped audit plus the standards that need human/agent judgment and size hotspots. |
| `pes update [--apply]` | Show the impact of newer standards/plugins (added, changed, breaking, migrations); apply only on request. |
| `pes doctor` | Tools, versions, catalogue, CI and agent-file sync. |
| `pes standards list\|show\|verify` | Browse the catalogue; `verify` checks schema, check coverage and rule fixtures. |
| `pes sync [--check]` | Regenerate `AGENTS.md`, `CLAUDE.md` and other adapters from the canonical source. |
| `pes context "<task>"` | Candidate files, dependencies, tests, contracts, docs, standards and constraints for a task. |
| `pes map` | Compact structural map (symbols, endpoints, Angular components), most depended-on files first. |
| `pes spec <kind> "<title>"` / `pes adr "<title>"` | Spec per work type (feature, bug, refactor, architecture, migration, debt) / architecture decision record. |
| `pes learn "<problem>"` | Turn a recurring correction into a rule proposal (root cause → strongest prevention). |
| `pes eval list\|prepare\|score` | Reference tasks any agent can attempt; scored by deterministic checks. |
| `pes ui open\|snapshot\|click\|fill\|expect\|screenshot\|errors\|close` | Use the running web app so an agent can verify its own UI change. |
| `pes flow run\|map` | Replay the user journeys in `flows/` (browser or HTTP) and generate `FEATURES.md` from them. |
| `pes gate` | Pre-integration gate: full validation grouped by stage (build/static, architecture, security, tests, contracts, governance) plus diff review. |
| `pes arch graph\|c4` | Module dependency graph (Mermaid) with cycle detection; C4 container overview with API contracts. |
| `pes prompt "<task>"` | Cache-friendly layered prompt (static, semi-static, dynamic, task) with a stable-prefix hash. |
| `pes workspace init\|status\|affected\|task\|validate` | Multi-repository work: dependency order, affected repos, cross-repo tasks, git worktrees. |
| `pes adopt [--baseline]` | Put an existing repository under PES; record existing failures (every check, builds and tests included) as exceptions with a ceiling. |
| `pes ratchet [--dry-run]` | Lower the baseline to what still fails today and drop entries you fixed. It never raises a ceiling; `pes gate` fails while an entry can shrink. |
| `pes skills list|install` | Recommended third-party skills (frontend design, Cloudflare security audit), pinned by commit, installed on demand. |
| `pes mcp` | Read-only MCP server (stdio) exposing the same commands as tools. |
| `pes metrics record\|report` | Record and summarise tokens, cost, retries, interventions — only what you provide, never estimated. |

## Try it

```powershell
./examples/tour.ps1
```

Runs the main commands on throwaway projects and shows their output (needs PowerShell 7, git and the .NET SDK).

## Your own rules

Keep a team's standards, checks and profiles in a separate private folder or repository and point `PES_PACKS` at it. See [examples/pack-acme](examples/pack-acme/README.md).

## Layout

```
crates/        pes-core, -assets, -standards, -plugin, -runner, -generate, -agents, -context, -migrate, -workspace, -ui, -cli
standards/     the catalogue (Markdown + TOML front matter)
plugins/       core + ecosystems (see `pes info plugins`): templates, checks, rule fixtures, instruction fragments
profiles/      project profiles and composite stacks
skills/        portable Agent Skills (SKILL.md)
instructions/  canonical protocol fragments rendered into AGENTS.md
evals/         reference tasks for agent evaluation
docs/          HOW_IT_WORKS.md, RESEARCH.md, GOVERNANCE.md, CONTENT_GUIDE.md, adr/
```
Content is embedded in the binary; set `PES_HOME=<checkout>` to read it from disk while authoring.

## Adding things

- A standard: see `docs/CONTENT_GUIDE.md`. A mandatory standard needs an executable check or a `manual_review_reason`.
- An ecosystem: add `plugins/<id>/` (manifest, templates, `checks.toml`, fixtures). No engine changes.
- A rule from a mistake: `pes learn "..."`, then follow the checklist it produces.
