# Changelog

## 0.1.0 (unreleased)
- Engine: standards registry, plugin contract, runner (native + command checks), generator, agent adapters, context (map, task context, prompt layers, metrics), migrate, workspace.
- Commands: create, adopt, validate, gate, audit, update, doctor, standards, info, sync, context, map, arch, prompt, metrics, learn, eval, spec, adr, workspace, mcp.
- Catalogue: 123 standards (see `standards/`), observability profiles, 10 project profiles.
- Plugins: core, dotnet (api, worker, cli), angular, react, vue, svelte, node-ts (api, cli, worker), python (service, cli, data), rust (cli, service, worker), go (cli, service, worker), infra (baseline). 21 stacks plus the `dotnet-angular` composite.
- Generator: the architecture overlay now follows the profile's architecture when the stack offers it (explicit `--architecture` still wins).
- Not included (toolchains not available to verify generated builds): Java, Flutter, React Native, Terraform.
- `pes skills list|install`: third-party skills pinned by commit (frontend design skills, Cloudflare security audit), fetched on demand with their licenses.
- The bundle normalizes CRLF to LF; `.gitattributes` forces LF (Windows checkouts with `autocrlf`).
- Docs: `docs/HOW_IT_WORKS.md`.
- Packs: private content directories (`PES_PACKS`, `~/.pes/packs/`) layered on the catalogue; add-only, `pes info packs`.
- `pes ui open|snapshot|click|fill|expect|screenshot|errors|close`: agents use the running app over the Chrome DevTools Protocol (skill `ui-verification`).
- React: no effects outside `src/core` (PES-FE-011), no comments (PES-DOC-007), `FEATURES.md` feature map (PES-AI-007).
- Checks: `file_contains` accepts `any = true`; fixes eval assertions that failed correct solutions by requiring the pattern in every file.
- `pes flow run|map`: user journeys in `flows/` replayed in a browser or over HTTP; `FEATURES.md` is generated from them.
- React, Angular, .NET: tests fail below a branch coverage floor (PES-TEST-011) and templates test limits and failures; feature map is mandatory (PES-AI-007).
- Comments banned in Angular and .NET too (PES-DOC-007); Angular effects banned outside `core` (PES-FE-011).
- Frontend templates ship an in-memory backend (`npm run api`) so the app and its flows run without a server.
- `pes validate` shows three findings per check and one line for exemptions; `--all` lists everything.
- `pes adopt --baseline` records one exception per failing check and file (`check`, `paths`), so violations in other files still fail. It used to exempt whole standards.
- `pes adopt` sets `source` when the code lives outside `src/`, and says which files the code rules do not read.
- Checks: `code_only = true` ignores strings, comments and Rust test modules; a tool missing from the project is skipped, not failed; Python checks no longer create `.venv` or caches.
- PES-SEC-012 and PES-SEC-004 now apply to Python (and 012 to Node): their checks never ran there.
- `pes context` and `pes map` read Python and JavaScript and say which files they cannot read.
- Flows: clean browser state per flow, absolute URLs and form bodies in requests; .NET APIs issue a development token at `POST /dev/token`.
- Packs can add rules to an existing stack (`plugins/<stack>/checks.d/`) under their own id prefix; example in `examples/pack-acme/`.
- `examples/tour.ps1`: guided tour of the commands on throwaway projects.
