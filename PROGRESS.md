# PES — Progreso

Última actualización: 2026-12-04. Requisitos: `context.md`. Diseño: `docs/DESIGN.md`, `docs/adr/`. Guía de contenido: `docs/CONTENT_GUIDE.md`. Gobernanza: `docs/GOVERNANCE.md`. Investigación: `docs/RESEARCH.md`.
Decisión del usuario: construir todo, en secuencia (no MVP).

## Estado: fases 0–5 completas para los ecosistemas con toolchain disponible

| Fase | Resultado verificado |
|---|---|
| 0 Research | Transcripción de Lauren Tan leída (ADR 0001); evaluación de herramientas en `docs/RESEARCH.md`. |
| 1 Arquitectura | Workspace Rust de 11 crates con límites de dependencia; esquemas de estándar, plugin, perfil. |
| 2 Core | 123 estándares; 10 perfiles + composite `dotnet-angular` + perfiles de observabilidad; `create/validate/doctor/standards/info`. |
| 3 IA | `sync` (AGENTS.md + CLAUDE.md/Cursor/Copilot), 13 skills, `context`, `map` (tree-sitter C#/TS/Rust), `metrics`, `prompt` (capas con hash de prefijo estable), `mcp` (servidor stdio de solo lectura). |
| 4 Gobernanza | `update` (impacto primero, migraciones guardadas), `adopt [--baseline] [--ecosystem]`, `audit`, `gate`, `learn`, `spec`, `adr`, `arch` (grafo de módulos, ciclos, C4), `eval` (5 tareas), `workspace` (multi-repo, worktrees). |
| 5 Ecosistemas | 10 plugins, 18 stacks: `dotnet-api/worker/cli`, `angular`, `react`, `vue`, `svelte`, `node-api/cli/worker`, `python-service/cli/data`, `rust-cli/service/worker`, `infra-baseline`. |

## Evidencia (ejecutada, Windows 11)
- `cargo fmt`, `cargo clippy --workspace --all-targets`: 0 avisos. `cargo test --workspace`: todo verde (26 tests de integración CLI + unitarios).
- `pes standards verify`: catálogo OK (123 estándares, 10 plugins; esquema, cobertura de checks, fixtures de reglas, referencias cruzadas de perfiles/skills/stacks).
- `PES_E2E=1 cargo test -p pes-cli e2e`: los 18 stacks + composite `dotnet-angular` se generan, instalan, compilan, pasan lint/tests y `pes validate` en fase full (657 s).
- Perfiles verificados además del por defecto: dotnet-api (modular-monolith, enterprise-application, microservices), node-api (microservices), python-service (minimal-api), python-data y rust-worker (ambos perfiles).
- Violaciones deliberadas detectadas con ubicación y fix en cada ecosistema probado (p. ej. `.Result`, `unwrap`/`println!`, `any`, `v-html`/`{@html}`, `except:`/`print`, `FROM :latest`, `privileged: true`, acción sin fijar).
- `pes adopt --baseline` sobre un proyecto Angular real; evals: las 5 tareas se preparan y puntúan como deben.

## No verificado todavía
- CI en GitHub (`KevinMatta/PES`, privado): 56 de 56 jobs en verde (run 47257758763): job `rust` (fmt, clippy, tests, `standards verify`) en Ubuntu/macOS/Windows y los proyectos generados en 3 SO × 18 stacks (`infra-baseline` excluido en macOS por falta de Docker en el runner). La primera ejecución encontró y corrigió una carrera en un test del worker .NET y el problema CRLF en Windows.
- Ningún agente real ha resuelto una tarea de `pes eval`; solo se probó `prepare/score`.
- Rutas por agente: `.cursor/rules/*.mdc` confirmado en docs de Cursor; `.github/copilot-instructions.md`, OpenCode y `.agents/skills` vienen de fuentes de comunidad.
- MCP: implementado contra el handshake 2025 y tolerante a modo sin estado; sin test de conformidad con la revisión 2026-07-28.
- Parte de las URLs y ids de reglas de analizadores en los estándares no se comprobaron en la web.
- Cifras de prompt caching: fuentes secundarias contradictorias, no se codifican.
- Infra: no se ejecutó `docker build` (daemon apagado) ni `kubectl apply --dry-run` (requiere clúster); se usó `kubectl kustomize` a mano.
- Vue/Svelte: las globs `detect` no se probaron con `adopt`; no se generó un composite con ellos. import-x no analiza `.vue`/`.svelte` (los checks `forbid_pattern` cubren parte).
- Python: el check `no-eval` no se demostró de punta a punta con una violación.
- Node: `detect` vacío a propósito (package.json/tsconfig son comunes con Angular); usar `pes adopt --ecosystem node-ts`.

## Limitaciones conocidas
- Detección de secretos propia (patrones de alta señal): no sustituye a un escáner dedicado en CI.
- El CI generado no ejecuta `pes validate` hasta que `pes` esté publicado (hoy ejecuta las puertas nativas del ecosistema).
- Mapa de repo: C#, TypeScript, Rust.

## Pendiente
- **Go** (decidido: go-service, go-cli, go-worker; stdlib primero): Go 1.27.4 instalado en `~\tools\go` (no está en PATH). El plugin `plugins/go` está a ~40% (plantillas de cli y service, falta `checks.toml`, el worker y la verificación) y no está en git; el worker se cortó por límite de uso.
- **Terraform**: cuando toque DevOps.
- **Móvil**: sin Flutter, React Native ni Java. Nativo de alto rendimiento: Swift para iOS (requiere macOS para verificar) y Rust o Kotlin nativo para Android (requiere SDK de Android).

## Cómo continuar
1. `PES_HOME=<repo>` permite editar estándares/plugins sin recompilar. `pes standards verify` tras cada cambio.
2. Nuevo ecosistema: `plugins/<id>/` según `docs/CONTENT_GUIDE.md`; probar con `pes create --stack <id> --verify`.
3. Siguiente paso recomendado: cerrar el plugin Go, re-ejecutar el CI y probar un agente real contra `pes eval`.
