# Cómo funciona PES

PES existe para una cosa: que el código que producen tú y los agentes no sea *slop* (código plausible pero sin criterio: funciones gigantes, errores tragados, tests que no prueban nada, dependencias a ciegas, UI genérica). La respuesta de PES no es un documento más largo de instrucciones: es **hacer cumplir las reglas con herramientas reales** y dejar la prosa solo para lo que requiere juicio.

## 1. Principio: la pirámide de confianza (Trust Pyramid)

Cinco capas, de más fuerte a más débil. Cada estándar declara en cuál se garantiza:

| Capa | Qué garantiza | Ejemplo en PES |
|---|---|---|
| `design` | El error es difícil de expresar | Plantillas con límites de módulo; en .NET, proyectos separados que no pueden referenciarse; en Rust/Go, paquetes `internal` |
| `static` | Analizadores, lint, tipos, reglas de dependencia | `dotnet build` con warnings=error, ESLint, `clippy -D warnings`, `ruff`, `mypy --strict`, `staticcheck`, `tsc --strict` |
| `test` | Comportamiento verificado | Tests de arquitectura, tests de integración, golden files, regresión por bug |
| `runtime` | Lo que solo se ve ejecutando | Logs estructurados, health checks, presupuestos de bundle, límites de recursos |
| `instructions` | Juicio humano o del agente | `AGENTS.md`, skills, specs, revisión |

Regla de oro: un estándar **MANDATORY** debe tener un check ejecutable o declarar `manual_review_reason`. `pes standards verify` falla si no. Y un check nativo sobre un estándar obligatorio necesita fixtures `pass` y `fail` (la regla se prueba a sí misma).

## 2. Piezas

- **Catálogo (`standards/`)**: 123 estándares en Markdown con front matter TOML. Id `PES-<CAT>-<NNN>`, nivel (mandatory/recommended/contextual), capa, a qué ecosistemas aplica. Categorías: SEC 12, PERF 11, TEST 10, FE 10, API 8, CPLX 7, CLEAN 7, QUAL 6, OBS 6, GOV 6, DOC 6, DB 6, ARCH 6, AI 6, SOLID 5, DEP 5, SIMPLE 4, PATT 2. 41 son MANDATORY.
- **Plugins (`plugins/<id>/`)**: un ecosistema = una carpeta declarativa (sin código de motor): `plugin.toml` (stacks, herramientas, detección), `checks.toml` (cómo se hace cumplir cada estándar, con mensaje y *fix* escrito para un agente), plantillas, job de CI, fragmento de instrucciones, fixtures de reglas. Hoy: core, dotnet, angular, react, vue, svelte, node-ts, python, rust, infra (y go en curso).
- **Perfiles (`profiles/`)**: minimal-api, modular-monolith, enterprise-application, saas, microservices, frontend-app, fullstack, cli, worker-service, data-processing, más el composite `dotnet-angular`. Fijan arquitectura, testing, seguridad y qué estándares extra aplican. La arquitectura es **proporcional**: una API mínima no recibe Clean Architecture (PES-ARCH-004).
- **Perfiles de observabilidad**: development, production, high-performance, high-reliability; añaden estándares (logs, métricas, trazas, presupuestos).
- **Skills (`skills/`)**: 13 propias (backend, frontend, seguridad, testing, refactor…) en formato Agent Skills, cargadas bajo demanda. Más las externas fijadas por commit (sección 7).
- **Evals (`evals/`)**: tareas de referencia para medir a un agente con checks deterministas.

## 3. Al crear un proyecto (`pes create --stack X --name N`)

1. Resuelve stack → plugin, perfil (por defecto el del stack) y arquitectura (la del perfil si el stack la ofrece; `--architecture` manda).
2. Renderiza plantillas por capas: `base/` + `profile-<id>/` + `arch-<id>/` (la última gana), con minijinja. Ya nace con: analizadores estrictos, formato, lockfile, tests de ejemplo que sí prueban comportamiento, tests de arquitectura, README (setup/run/test), ADR 0001, `.gitignore`, `.editorconfig`.
3. Ensambla el CI desde el `ci/job.yml.jinja` de cada plugin (puertas de calidad reales).
4. Escribe estado de PES: `.pes/pes.toml` (versiones de PES, estándares, plantillas, plugins, integración de agentes), `.pes/standards.lock.toml` (instantánea de estándares aplicables), `.pes/exceptions.toml`, `.pes/instructions/project.md`.
5. Genera instrucciones de agente desde una única fuente canónica: `AGENTS.md` (base portable, ≤150 líneas, lo exige PES-AI-002), `CLAUDE.md` (importa AGENTS.md), `.cursor/rules/pes.mdc`, `.github/copilot-instructions.md`, y skills en `.agents/skills` y `.claude/skills`.
6. `--verify` instala, compila, corre lint y tests y ejecuta `pes validate` completo. Si algo falla, el comando falla: la plantilla nunca queda "casi bien".

## 4. Desarrollar en un proyecto ya empezado

**Adopción** (`pes adopt`): detecta ecosistemas (o `--ecosystem plugin[:dir]`), añade `.pes/` y las instrucciones sin tocar código. Con `--baseline` registra cada fallo actual como excepción con fecha: la deuda existente queda *rastreada* y lo nuevo se bloquea.

**Ciclo diario** (lo que el `AGENTS.md` obliga a seguir):
1. `pes context "<tarea>"`: archivos candidatos, dependencias, tests, contratos, docs, estándares y restricciones. El agente no recorre el repo entero (menos tokens, menos alucinación). `pes map` da el mapa estructural (tree-sitter: C#, TS, Rust). `pes prompt` ensambla un prompt en capas (estática, semi-estática, dinámica, tarea) con hash del prefijo estable para aprovechar caché.
2. `pes spec <feature|bug|refactor|architecture|migration|debt> "<título>"`: especificación antes de código (spec-driven). Decisiones de arquitectura: `pes adr`.
3. Implementar en pasos pequeños; tras cada edición `pes validate --phase fast` (checks rápidos de archivos y patrones).
4. Antes de dar algo por hecho: `pes validate` (full) y `pes gate`. El protocolo (PES-AI-001) exige **evidencia verificable**: salida real de comandos, no "debería funcionar".
5. Si repites una corrección: `pes learn "<problema>"` la convierte en propuesta de regla (causa raíz → prevención más fuerte posible) y sigue el proceso de gobernanza.
6. Multi-repo: `pes workspace` (orden de dependencias, repos afectados, tareas cruzadas, git worktrees).
7. Arquitectura: `pes arch graph` (grafo de módulos Mermaid con detección de ciclos) y `pes arch c4`.

## 5. Validar que el código no sea slop (`pes validate`, `pes gate`)

`pes validate` ejecuta checks reales y normaliza la salida: error/aviso con archivo:línea, estándar violado y el *fix* sugerido. Tipos de check: `file_exists`, `file_contains`, `forbid_pattern`, `max_lines`, `command` (ejecuta la herramienta del ecosistema) y nativos (`no_secrets`, `instructions_sync`, `lock_valid`, `docs_baseline`). Fases: `fast` (archivos y patrones) y `full` (incluye build, lint, tests, auditoría de dependencias).

Qué cierra concretamente cada familia de slop:

| Slop típico | Regla (nivel) | Cómo se hace cumplir |
|---|---|---|
| Funciones enormes/enredadas | CPLX-001/002/003 complejidad, anidamiento, parámetros (M); CLEAN-003 tamaño de archivo (M) | Umbrales en analizadores/lint del ecosistema + `max_lines` |
| Errores tragados, `catch` vacío, `unwrap`/`except:` | CLEAN-005 (M), QUAL-001 warnings=error (M) | clippy/Roslyn/ESLint/ruff; patrones prohibidos |
| Tests que no prueban nada | TEST-002 (M), TEST-004 regresión por bug (M), TEST-001 (M) | Patrones de aserciones tautológicas, tests de arquitectura, evals |
| Lógica de negocio en controladores/componentes | ARCH-001/002 (M) | Tests de dependencias entre capas |
| Dependencias circulares | ARCH-006 (M) | Analizadores + `pes arch` (Tarjan) |
| Secretos en el código | SEC-001 (M) | Escáner nativo de patrones de alta señal (no sustituye a un escáner dedicado en CI) |
| Entrada sin validar, SQL concatenado, HTML inseguro, `eval` | SEC-002/004/003/012 (M) | Esquemas/validación obligatorios, patrones prohibidos, lint de plantillas |
| Auth ausente en endpoints | SEC-005 (M) | Deny-by-default en la plantilla + tests |
| Dependencias vulnerables | SEC-011 (M) | `dotnet list --vulnerable`, `npm audit`, `cargo audit`, `uv audit`, `govulncheck` |
| `console.log`/`print` como logging | OBS-001 (M) | Prohibidos; logger estructurado en plantilla |
| Bloqueo sobre async (`.Result`) | PERF-001 (M) | Analizador/regla del ecosistema |
| Sin presupuestos de rendimiento | PERF-006 (M) | Budgets de bundle (frontend), límites en servicios |
| Instrucciones desfasadas | GOV-003 (M), AI-002 (M) | `instructions_sync` compara lo generado con lo escrito |
| Migraciones/DB a mano | DB-001 (M) | Migraciones versionadas |
| UI genérica y poco accesible | FE-003 (M, lint a11y), FE-* | ESLint a11y + skills de diseño (sección 7) |

(M = mandatory.) Lo que no es automatizable (diseño de dominio, nombres, trade-offs) queda en `pes audit`, que lista los estándares que requieren juicio y los *hotspots* de tamaño.

**`pes gate`** (antes de integrar): validación completa agrupada por etapa (build/estática, arquitectura, seguridad, tests, contratos, gobernanza) más revisión del diff: cambios de código sin tests, manifiestos de dependencias modificados (confirmar que son justificadas y fijadas), nuevas excepciones en `exceptions.toml` y diffs demasiado grandes.

**Excepciones**: nunca silenciosas. Una desviación va a `.pes/exceptions.toml` con estándar, motivo y fecha; `validate` las muestra como "exentas". (GOV-002)

## 6. Gobernanza y mejora continua

- SemVer por componente: PES, estándares, plantillas, cada plugin y la integración de agentes (`docs/GOVERNANCE.md`).
- `pes update` muestra impacto (añadido, cambiado, eliminado, *breaking*) antes de tocar nada; `--apply` ejecuta solo migraciones declaradas por el plugin (crear si falta, reemplazar si no fue personalizado, borrar si contiene). Nunca toca excepciones, ADR ni código de aplicación.
- Una regla nueva entra como RECOMMENDED y se promueve tras medir falsos positivos; 7 pasos documentados. Una sugerencia de un agente nunca se vuelve regla global sola.
- Métricas (`pes metrics`): solo lo que se registra (tokens, coste, reintentos, intervenciones); nunca estimaciones presentadas como medición.
- Evals (`pes eval list|prepare|score`): tareas reales por ecosistema, puntuadas por checks deterministas.

## 7. Skills

Propias (en el binario): backend, frontend, base de datos, seguridad, testing, refactor, performance, documentación, revisión de código, spec-driven, arquitectura, desarrollo de features, mejora continua.

Externas (`skills/external.toml`, **fijadas por commit**, nunca vendidas): `pes skills list` / `pes skills install` clonan solo ese commit (git sparse + shallow) a `.agents/skills` y `.claude/skills` junto con la licencia upstream, y dejan una marca para saber si están al día; nunca pisan un directorio que PES no instaló salvo `--force`.
- Frontend (angular/react/vue/svelte): `emil-design-eng` (Emil Kowalski, MIT), `impeccable` (Apache-2.0), `taste-skill` (MIT), `ui-ux-pro-max` (MIT; necesita python3 para su buscador).
- Todos los proyectos: `cloudflare-security-audit` (Cloudflare, MIT; instalada con otro nombre porque PES ya trae `security-audit`): auditoría de seguridad en fases que solo reporta hallazgos explotables verificados.
Actualizar un `rev` es un cambio deliberado (revisar el diff upstream primero).

## 8. Límites honestos

- Las skills y `AGENTS.md` son instrucciones: un agente puede ignorarlas. Por eso lo importante está en `validate`/`gate`/CI, no en la prosa.
- El CI multi-SO está escrito; su primera ejecución real es la del repo en GitHub.
- Ningún agente real ha pasado todavía por `pes eval`.
- Las skills externas confían en el contenido upstream: por eso van fijadas y con licencia; revisa el diff antes de subir un `rev`.
