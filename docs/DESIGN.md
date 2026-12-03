> Status of this document: the original proposal. What was actually built and verified is in `PROGRESS.md`; decisions are in `docs/adr/`; tool evaluations are in `docs/RESEARCH.md`.

# PES — Diseño propuesto (Fase 0 + Fase 1, pendiente de aprobación)

Estado: **propuesta**. No hay código todavía. Ver `PROGRESS.md` para continuar en otra sesión.

## 1. Decisiones clave

| # | Decisión | Justificación | Alternativa descartada |
|---|----------|---------------|------------------------|
| D1 | CLI y núcleo en **Rust** (workspace de crates) | Binario único multiplataforma, sin runtime, regla global del usuario (Rust antes que Python). Entorno: rustc 1.97, dotnet 10, node 24 ya instalados | Node/TS (requiere runtime), Python |
| D2 | Plugins de ecosistema = **paquetes declarativos** (carpeta con `plugin.toml` + templates + checks), no código compilado | Sin ABI ni carga dinámica; añadir un ecosistema = añadir una carpeta; testeable con fixtures. Los plugins integrados van embebidos en el binario | Plugins WASM/dylib (complejidad sin demanda real) |
| D3 | Los estándares son **archivos Markdown con frontmatter TOML** (`+++`), validados contra un esquema | Legibles por humanos y agentes; el esquema cubre los 15 campos de §2 del contexto. TOML evita `serde_yaml` (deprecado) | YAML puro; JSON |
| D4 | **Enforcement = ejecutar herramientas reales** (dotnet build/analyzers, ESLint, tsc, gitleaks…) y normalizar su salida a un esquema común; checks propios en Rust solo para lo que ninguna herramienta cubre (archivos requeridos, instrucciones sincronizadas, versión PES, dependencias prohibidas) | Principio nº1: determinista sobre Markdown. No reimplementar linters | Reimplementar reglas en Rust |
| D5 | Instrucciones de agente: **fuente canónica única** en `.pes/instructions/` → `pes sync` genera `AGENTS.md` (formato abierto, base), `CLAUDE.md`, `.cursor/rules`, `.github/copilot-instructions.md`, config OpenCode | Evita mantener 5 copias. `validate` falla si lo generado está desactualizado | Mantener cada archivo a mano |
| D6 | Skills en formato **Agent Skills (`SKILL.md`)**, estándar abierto hoy bajo la Agentic AI Foundation | Portable entre agentes; si un agente no las soporta, `AGENTS.md` referencia el comando `pes` equivalente | Formato propietario |
| D7 | Mapa del repo con **tree-sitter** (crates Rust) y búsqueda estructural con **ast-grep** (core en Rust); ripgrep como fallback | Reutilizar, no construir. Fase 3 | LSP propio |
| D8 | **No usar Nx ni Backstage** como base | Resuelven monorepos/portales de equipo; PES es un generador + validador personal. Se puede *generar* un workspace Nx más adelante si un stack lo pide | Construir sobre Nx |
| D9 | **Spec-driven**: compatible con la estructura de GitHub Spec Kit en vez de reinventarla; PES aporta plantillas por tipo de trabajo (feature, bug, refactor, migración) y su validación | Spec Kit ya está maduro y es agnóstico de agente | Flujo propio completo |
| D10 | Sin dashboard web. Métricas de tokens: solo lo que expongan las APIs/logs reales; sin estimaciones presentadas como medición | Contexto §16, §6.5 | — |

## 2. Componentes y límites de módulo

```
pes (binario)                       crates/
 ├─ pes-cli          clap; solo parseo de args + render de salida. Cero lógica.
 ├─ pes-core         tipos del dominio: Standard, Profile, Finding, Report, Version.
 ├─ pes-standards    carga/valida el registry (frontmatter TOML), consulta por contexto.
 ├─ pes-plugin       contrato Plugin: manifest, templates, checks, instrucciones. Carga desde embebido o ruta.
 ├─ pes-runner       ejecuta checks (procesos externos + checks nativos) → Findings normalizados.
 ├─ pes-generate     motor de templates (minijinja) + perfiles → proyecto en disco. Sin llamadas a red.
 ├─ pes-agents       sync de instrucciones canónicas → formatos por agente; export de skills.
 ├─ pes-context      (Fase 3) repo map, task context builder, métricas.
 └─ pes-migrate      (Fase 4) diff de versiones, migraciones, excepciones.
```

Reglas de dependencia (se verifican con `cargo deny`/test de arquitectura en el propio PES):
`cli → {generate, runner, agents, standards}` · `generate/runner/agents → {plugin, standards} → core` · `core` no depende de nada interno · nadie depende de `cli`.

## 3. Contrato de plugin de ecosistema

```
plugins/dotnet/
  plugin.toml        # id, versión, lenguajes, tipos de proyecto, herramientas requeridas
  templates/         # árboles de archivos .jinja por (profile × arquitectura)
  enforcement/       # .editorconfig, Directory.Build.props, analyzers, eslint.config…
  checks.toml        # standard-id → comando | check nativo → parser de salida
  instructions/      # fragmentos de instrucciones del ecosistema (se fusionan en AGENTS.md)
  tests/fixtures/    # proyectos generados esperados
```

Un plugin declara qué *standard-ids* sabe hacer cumplir y cómo. Un estándar MANDATORY sin check en un ecosistema que lo aplica ⇒ `pes validate` del propio registry falla (no hay reglas "solo de palabra").

## 4. Esquema de estándar (resumen)

Frontmatter: `id, name, category, level (mandatory|recommended|contextual), applies_to[], version, enforcement[{plugin, tool, check}], exceptions, references[]`. Cuerpo Markdown: descripción, justificación, ejemplos correctos/incorrectos. Tests de la regla: fixture que debe pasar y fixture que debe fallar (obligatorio para MANDATORY).

## 5. Versionado

Cada proyecto generado lleva `.pes/pes.lock.toml` con: versión de PES, de templates, de standards, de cada plugin, de integración de agentes, y `.pes/exceptions.toml` (excepción + razón + fecha). SemVer por componente; `pes update` calcula el diff y exige confirmación; nunca toca decisiones listadas en excepciones/ADR.

## 6. Perfiles

TOML declarativo: `minimal-api`, `modular-monolith`, `fullstack`, `frontend-app`, `cli`, `worker`. Cada uno fija arquitectura, estándares incluidos por nivel, testing, seguridad, performance y contexto de agente. MVP: 3 perfiles.

## 7. MVP realista (Fase 2)

Incluye: Standards Registry (~25 estándares con enforcement real) · plugin **dotnet** (API) · plugin **angular** · 3 perfiles · `pes create`, `pes validate`, `pes doctor`, `pes standards`, `pes info` · `pes sync` de instrucciones (AGENTS.md + CLAUDE.md primero) · enforcement inicial (EditorConfig + analyzers .NET, ESLint + TS strict, detección de secretos) · tests automáticos.
Fuera del MVP: `audit`, `update`, repo map, evals, métricas, otros ecosistemas.

**Criterio de "hecho" del MVP**: `pes create --stack dotnet-api` y `--stack angular` generan proyectos que **compilan, pasan sus tests y `pes validate`** en Windows; un fixture con violación deliberada hace fallar `validate` con el fix sugerido. Linux/macOS vía CI (GitHub Actions matrix).

## 8. Reutilización vs. construcción

| Reutilizar | Construir |
|------------|-----------|
| clap, serde, toml, minijinja, walkdir/ignore, tree-sitter, ast-grep-core, semver | Registry de estándares y su esquema |
| dotnet analyzers, Roslyn, ESLint, typescript-eslint, gitleaks/similar, ArchUnitNET o NetArchTest (elegir en Fase 2 tras revisar mantenimiento) | Contrato de plugin y runner normalizado |
| Estructura de Spec Kit, formato Agent Skills, AGENTS.md | Sync de instrucciones, perfiles, validador de versión/excepciones |

## 9. Riesgos técnicos

1. **Derivar hacia plataforma abstracta** → mitigación: solo dotnet + angular en MVP; el contrato se ajusta con el segundo plugin real, no antes.
2. **Fragilidad de parsear salida de herramientas** → preferir salida estructurada (SARIF/JSON) y fixtures de regresión por herramienta/versión.
3. **Rutas/formatos de cada agente cambian** → no asumir: verificar contra documentación oficial al implementar `pes-agents`; capa de adaptadores aislada.
4. **Templates que compilan hoy y se rompen mañana** (versiones de dotnet/Angular) → pinning de versiones + test de generación que compila en CI.
5. **Falsos positivos en reglas nuevas** → ciclo de gobernanza §12: nueva regla entra como RECOMMENDED y se promueve tras evaluación.
6. **Windows primero, otros SO después** → rutas con `std::path`, sin shell scripts en el núcleo, matrix CI desde el día 1.
7. **Trust Pyramid**: mis fuentes sobre la charla de Lauren Tan son resúmenes secundarios; el diseño sigue tu descripción de las cinco capas, no detalles de la charla original.

## 10. Métricas de éxito

- Tiempo de `create` → proyecto verde (compila + tests + validate): objetivo < 2 min tras la primera restauración de paquetes.
- 100 % de estándares MANDATORY con check ejecutable y fixture pass/fail.
- 0 estándares críticos que dependan solo de Markdown.
- Tamaño de `AGENTS.md` generado acotado (objetivo ≤ ~150 líneas; el detalle va a skills/docs on-demand).
- Cada corrección repetida ≥ 2 veces termina como regla/enforcement (Fase 4 en adelante).

## 11. Estructura de repositorio

```
PES/
  Cargo.toml (workspace)   crates/…
  standards/<categoria>/<id>.md
  profiles/*.toml
  plugins/{dotnet,angular}/…
  skills/<nombre>/SKILL.md
  docs/ (DESIGN.md, adr/)   PROGRESS.md   context.md
  tests/ (e2e: generar → compilar → validar)
```

## 12. Fases (resumen)

0. Research (hecho a nivel de decisión; verificación fina por herramienta se hace al integrarla) → 1. Esquemas y esqueleto del workspace → 2. MVP → 3. IA (context/skills/repo map) → 4. Gobernanza (update/migrate/audit/evals) → 5. Más ecosistemas según demanda.
