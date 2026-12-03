# PES — Research and tool evaluation (Phase 0)

Method: for each candidate, the problem it solves, alternatives, cost, maintenance, compatibility, complexity and real benefit
for PES, then a decision. Facts marked *(verified)* were checked against a source during this work; *(unverified)* are from
prior knowledge and must be re-checked before relying on them. Dated 2026-12-03.

## Decisions at a glance

| Candidate | Decision | Why |
|---|---|---|
| Nx | **Not a dependency.** May be *generated* for a JS monorepo later | Solves "change/add code inside one monorepo consistently" *(unverified)*; PES is a cross-ecosystem generator + validator |
| Backstage | **Not used** | Developer portal/catalog for many teams *(unverified)*; a personal CLI needs none of it. Revisit only for multi-person orgs |
| `dotnet new` templates | **Not used for generation; `dotnet` CLI used for restore/build/test** | Templates are .NET-only; PES needs one mechanism across ecosystems and overlays by profile |
| GitHub Spec Kit | **Compatible, not reimplemented** | Active, 1.0, ~30 agent integrations *(verified)*; PES adds per-work-type specs (`pes spec`) and validation, no dependency |
| OpenTelemetry | **Adopted as the contextual standard OBS-003** | Vendor-neutral; enabled by the observability profile, not forced on small apps |
| ESLint (+ angular-eslint) | **Adopted** (Angular/TS plugins) | De facto TS static enforcement; custom rules available when a ban needs one |
| Roslyn analyzers / .NET code analysis | **Adopted** (dotnet plugin) | Built into the SDK; `TreatWarningsAsErrors`, CA rules, `.editorconfig` |
| ArchUnitNET | **Adopted** for .NET architecture tests | TngTech.ArchUnitNET 0.13.5 current on NuGet, Apache-2.0, xUnit v3 adapter exists *(verified)* |
| NetArchTest | **Not used** | Could not confirm current maintenance in this research *(unverified)*; ArchUnitNET is richer and verified current |
| tree-sitter | **Adopted** for the repository map | Rust crates for C#/TypeScript/Rust grammars compile and parse in PES tests |
| ast-grep | **Not a dependency yet** | `ast-grep-core` exists as a Rust library over tree-sitter (0.43.0 seen) *(verified)*; PES's map needs symbols, not pattern rewriting. Revisit for `forbid_pattern` rules that need structure |
| Agent Skills (SKILL.md) | **Adopted** as the portable skill format | Open standard donated to the Agentic AI Foundation *(verified)* |
| AGENTS.md | **Adopted** as the portable base instruction file | Same foundation *(verified)*; other formats are thin adapters generated from one source |
| MCP | **Optional adapter** (`pes mcp`) over the same functions as the CLI | Spec revision 2026-07-28 removes the mandatory `initialize` handshake (stateless); legacy `initialize` still answered *(verified)*. CLI remains the baseline for agents without MCP |
| Sentry / Prometheus / Grafana | **Contextual** (OBS-004, OBS-003 profile) | Valuable when there is a deployment to observe; not scaffolded for small apps |
| Secret scanning | **Built-in high-signal scanner + recommend a dedicated scanner in CI** | No external dependency for the baseline gate |
| SBOM / licenses | **Contextual standards** (DEP-002/003) using ecosystem tools (`npm sbom`, CycloneDX for .NET) | Only active when a profile opts in |

## Prompt caching (context engineering, §6.4)

Providers differ and the sources conflict on figures; PES therefore **does not hard-code prices or TTLs**. What is stable enough to design for:

- All major providers cache a **stable prefix**: put static content first, volatile content last.
- Anthropic: explicit cache markers; cache reads bill at a fraction of input (0.1x in the sources found), writes carry a premium (1.25x for the 5-minute tier, 2x for the 1-hour tier) *(per secondary sources, verify against current pricing)*.
- OpenAI: automatic prefix caching, no write premium, minimum prefix about 1,024 tokens, discount varies by model *(secondary sources conflict)*.
- Gemini: implicit caching plus explicit caches billed for storage time *(secondary sources)*.
- Prompts below a provider's minimum are silently not cached.

`pes prompt` assembles the four layers in cache-friendly order and prints a stable-prefix hash, so a changed prefix (a cache miss) is visible:
**static** (protocol, standards index) → **semi-static** (project notes, skills index, architecture map) → **dynamic** (git state, recent changes) → **task** (task context).

## Findings that shaped the design

1. Instructions are the least reliable layer; every correction should become code (lint rule, test, design change). *(Lauren Tan, AI Engineer CODE 2026, transcript read directly.)*
2. A MANDATORY rule without an executable check is a documentation bug, so the catalogue verifier fails on it.
3. Messages of checks are instructions for agents ("fix the root cause"), not just diagnostics.
4. Verification beats review: agents should produce proof (test output, `pes validate`), humans review proof.

## Sources
- Talk transcript: https://ai.engineer/talks/O_zcc6Xl12g-all-code-is-slop-except-mine
- Agent Skills: https://agentskills.io/ · Donation: https://www.anthropic.com/news/donating-agent-skills-to-the-agentic-ai-foundation
- Spec Kit: https://github.github.com/spec-kit/
- ArchUnitNET: https://www.nuget.org/packages/TngTech.ArchUnitNET
- ast-grep-core: https://docs.rs/ast-grep-core
- MCP spec: https://modelcontextprotocol.io/specification/latest/changelog
- Prompt caching overview (secondary): https://www.developersdigest.tech/blog/prompt-caching-across-ai-providers-2026
