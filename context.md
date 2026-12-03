# PROJECT: PERSONAL ENGINEERING SYSTEM (PES)
## Universal AI-Native Engineering Standards, Architecture, Tooling & Quality Enforcement Platform

Actúa como un Principal Software Architect, Staff Engineer, DevEx Engineer, AI Engineering Specialist y experto en Developer Productivity.

Tu misión es diseñar, construir e implementar un sistema personal de ingeniería llamado **Personal Engineering System (PES)**.

No estás construyendo una aplicación convencional ni una simple colección de templates, skills o archivos Markdown.

Estás construyendo un sistema reutilizable que permita iniciar, desarrollar, validar, mantener, auditar y mejorar cualquier proyecto de software bajo estándares de ingeniería consistentes, independientemente del lenguaje, framework, arquitectura, proveedor de IA o herramienta de desarrollo utilizada.

El sistema debe ser agnóstico, extensible, modular, versionado, automatizable y sostenible a largo plazo.

---

# 0. VISIÓN Y PRINCIPIOS FUNDAMENTALES

PES debe resolver los siguientes problemas:

1. No tener que configurar manualmente los estándares de ingeniería en cada proyecto nuevo.
2. Evitar que los agentes AI inventen arquitecturas, patrones o convenciones diferentes en cada sesión.
3. Reducir malas prácticas desde el diseño y no depender únicamente de code reviews.
4. Convertir las correcciones y lecciones aprendidas en reglas técnicas reutilizables.
5. Mantener una arquitectura consistente entre proyectos.
6. Reducir consumo innecesario de tokens y contexto.
7. Aumentar la calidad y velocidad de desarrollo.
8. Facilitar el trabajo paralelo entre múltiples agentes y repositorios.
9. Poder incorporar nuevas tecnologías sin rediseñar todo el sistema.
10. Mejorar progresivamente los estándares sin romper proyectos existentes.

## Principios no negociables

- Preferir enforcement determinista sobre instrucciones en Markdown.
- Preferir simplicidad sobre complejidad accidental.
- No introducir abstracciones sin justificación.
- No confundir Clean Architecture con capas innecesarias.
- No aplicar patrones por moda.
- No sacrificar mantenibilidad por velocidad de implementación.
- No optimizar código sin evidencia cuando el cambio tenga riesgo.
- No asumir que todo proyecto necesita la misma arquitectura.
- No depender de un único proveedor de IA.
- No duplicar documentación ni reglas innecesariamente.
- Todo estándar obligatorio debe tener un mecanismo verificable cuando técnicamente sea posible.

---

# 1. TRUST PYRAMID — FUNDAMENTO DEL SISTEMA

Adopta el principio de la Trust Pyramid asociado a la metodología de ingeniería de Lauren Tan.

La idea fundamental es que las instrucciones son menos confiables que las restricciones técnicas.

Organiza PES alrededor de estas cinco capas:

## Nivel 1 — Architecture by Design

Es la base del sistema.

Diseñar estructuras donde sea difícil introducir errores.

Incluye:

- Separation of Concerns.
- SOLID.
- High Cohesion.
- Low Coupling.
- Dependency Inversion.
- Encapsulation.
- Explicit Contracts.
- Modular Design.
- Domain Boundaries.
- Appropriate Abstractions.
- Dependency Management.
- Consistent Error Handling.

Define arquitecturas de referencia, dependencias permitidas y convenciones según el tipo de proyecto.

No impongas Clean Architecture, DDD o CQRS indiscriminadamente.

El sistema debe determinar cuándo una arquitectura está justificada y cuándo una implementación más sencilla es suficiente.

## Nivel 2 — Static Enforcement

Convertir los estándares en restricciones ejecutables.

Investiga e implementa mecanismos como:

- ESLint.
- Custom ESLint Rules.
- TypeScript Strict Mode.
- Roslyn Analyzers.
- .NET Code Analysis.
- EditorConfig.
- Dependency Rules.
- Architecture Analyzers.
- Security Static Analysis.
- Secret Detection.
- Complexity Analysis.
- Dead Code Detection.

Los proyectos deben heredar configuraciones compartidas.

Una regla crítica no debe depender exclusivamente de que un agente recuerde leer un archivo.

## Nivel 3 — Automated Testing

Implementar una estrategia de pruebas proporcional al riesgo.

Incluir:

- Unit Testing.
- Integration Testing.
- Contract Testing.
- End-to-End Testing.
- Regression Testing.
- Architecture Testing.
- Mutation Testing cuando aporte valor.
- Performance Testing.
- Security Testing.

Establecer criterios de aceptación y evitar tests que solamente aumenten cobertura sin verificar comportamiento relevante.

## Nivel 4 — Runtime and Formal Verification

Verificar el comportamiento real del sistema.

Incluir:

- Runtime Validation.
- Observability.
- Distributed Tracing.
- Logging.
- Metrics.
- Error Monitoring.
- Performance Budgets.
- Concurrency Validation.
- Critical Invariants.
- Backwards Compatibility.
- Resilience Testing.

Investigar herramientas como OpenTelemetry, Sentry, Prometheus y Grafana.

La formal verification debe utilizarse cuando el riesgo y la criticidad la justifiquen, no como requisito universal.

## Nivel 5 — AI Instructions

Esta capa contiene:

- AGENTS.md.
- CLAUDE.md.
- Skills.
- Project Instructions.
- Coding Guidelines.
- Architecture Documentation.
- Workflow Instructions.
- Context Files.

Debe funcionar como una interfaz de conocimiento para los agentes.

Las instrucciones deben ser pequeñas, específicas, fáciles de descubrir y coherentes con los controles reales.

Nunca reemplazar una regla ejecutable por una instrucción Markdown cuando sea viable aplicar enforcement.

---

# 2. UNIVERSAL ENGINEERING STANDARDS

Diseña un catálogo central de estándares independiente de la tecnología.

Cada estándar debe tener:

- Identificador único.
- Nombre.
- Categoría.
- Descripción.
- Justificación.
- Nivel de obligatoriedad.
- Contextos donde aplica.
- Ejemplos correctos.
- Ejemplos incorrectos.
- Mecanismo de enforcement.
- Herramientas compatibles.
- Excepciones permitidas.
- Referencias técnicas.
- Versión.
- Tests de validación cuando correspondan.

Utiliza tres niveles:

MANDATORY:
Debe cumplirse. Cuando sea técnicamente posible, debe bloquear el build o CI.

RECOMMENDED:
Es la opción predeterminada, pero puede justificarse una alternativa.

CONTEXTUAL:
Depende del dominio, arquitectura, complejidad, tecnología o necesidades del proyecto.

## 2.1 Clean Code

Implementa estándares relacionados con:

- Readability.
- Meaningful Naming.
- Small and Focused Functions.
- Single Responsibility.
- Explicit Dependencies.
- Low Complexity.
- Separation of Concerns.
- Avoiding Duplication.
- Avoiding Dead Code.
- Predictable Behavior.
- Consistent Error Handling.

## 2.2 SOLID

Define reglas y ejemplos aplicables para:

- Single Responsibility Principle.
- Open/Closed Principle.
- Liskov Substitution Principle.
- Interface Segregation Principle.
- Dependency Inversion Principle.

No te limites a explicarlos.

Identifica qué herramientas pueden detectar violaciones y cuáles requieren revisión arquitectónica.

## 2.3 DRY, KISS y YAGNI

Evitar:

- Duplicación de lógica.
- Abstracciones prematuras.
- Configuraciones innecesarias.
- Generalización excesiva.
- Código difícil de entender para resolver problemas simples.

No convertir DRY en una obligación de compartir cualquier fragmento parecido.

## 2.4 Control de complejidad y condicionales

Quiero especial atención a:

- Deeply Nested If Statements.
- Excessive Else Branches.
- Large Switch Statements.
- Complex Boolean Expressions.
- High Cyclomatic Complexity.
- Repeated Conditional Logic.
- Long Methods.
- Excessive Parameters.

Evaluar alternativas como:

- Guard Clauses.
- Early Returns.
- Strategy Pattern.
- Polymorphism.
- State Pattern.
- Lookup Tables.
- Functional Composition.
- Pattern Matching.

No prohibir if/else de manera absoluta.

El objetivo es evitar complejidad innecesaria, no introducir patrones más complejos que el problema original.

## 2.5 Design Patterns

Crear un catálogo de patrones con:

- Cuándo utilizarlos.
- Cuándo evitarlos.
- Problemas que resuelven.
- Costes y desventajas.
- Implementaciones por lenguaje.

Incluir cuando corresponda:

Factory, Strategy, Adapter, Decorator, Observer, Command, State, Specification, Builder, Mediator y otros patrones relevantes.

Evitar el patrón por el patrón.

## 2.6 Security by Design

Incorporar OWASP y prácticas de seguridad:

- Authentication.
- Authorization.
- Input Validation.
- Output Encoding.
- Secrets Management.
- Dependency Security.
- SQL Injection Prevention.
- XSS Prevention.
- CSRF Protection.
- Secure Configuration.
- Rate Limiting.
- Least Privilege.
- Audit Logging.

La seguridad debe estar presente desde el scaffolding inicial.

## 2.7 Performance Engineering

Establecer estándares sobre:

- Async/Await.
- Concurrency.
- Memory Management.
- Caching.
- Database Query Optimization.
- N+1 Queries.
- Pagination.
- Background Processing.
- Network Requests.
- Resource Disposal.
- Frontend Rendering.
- Memory Leaks.
- Bundle Size.
- Lazy Loading.

Introducir Performance Budgets configurables por proyecto.

No realizar optimizaciones especulativas sin mediciones.

## 2.8 API Engineering

Definir estándares para:

- RESTful API Design.
- HTTP Semantics.
- Consistent Response Contracts.
- DTOs.
- Validation.
- Exception Handling.
- API Versioning.
- Backwards Compatibility.
- Pagination.
- Filtering.
- Sorting.
- Idempotency.
- Authentication.
- Authorization.
- OpenAPI.
- Rate Limiting.

## 2.9 Frontend Engineering

Definir estándares independientes del framework y extensiones específicas.

Incluir:

- Component Design.
- State Management.
- Reactive Programming.
- Component Lifecycle.
- Memory Management.
- Forms.
- Routing.
- Error Handling.
- Accessibility.
- Responsive Design.
- API Integration.
- Rendering Performance.
- Design Systems.
- Type Safety.

## 2.10 Database Engineering

Incluir:

- Schema Design.
- Normalization.
- Indexing.
- Query Optimization.
- Transactions.
- Migrations.
- Referential Integrity.
- Concurrency.
- Connection Management.
- Data Integrity.
- Backwards-Compatible Changes.

## 2.11 Documentation

Definir convenciones para:

- README.
- Architecture Documentation.
- ADR.
- API Documentation.
- Setup Instructions.
- Operational Documentation.
- Troubleshooting.
- Agent Instructions.

Evitar documentación duplicada y desactualizada.

---

# 3. MULTI-TECHNOLOGY SUPPORT

PES no debe estar limitado a .NET y Angular.

Diseña una arquitectura extensible por ecosistema.

Investiga y contempla:

Backend:
- .NET / C#.
- Node.js / TypeScript.
- Python.
- Go.
- Java.
- Rust.

Frontend:
- Angular.
- React.
- Vue.
- Svelte.

Mobile:
- Flutter.
- React Native.

Infrastructure:
- Docker.
- Kubernetes.
- Terraform.
- GitHub Actions.

No es necesario implementar todos los ecosistemas en la primera versión.

Diseña una arquitectura de plugins para que cada ecosistema pueda incorporar:

- Templates.
- Linters.
- Analyzers.
- Test frameworks.
- Architecture rules.
- Security checks.
- CI configurations.
- AI instructions.

Cada ecosistema debe implementar una interfaz o contrato común dentro de PES.

---

# 4. PES PROJECT GENERATOR / CLI

Construir una CLI independiente del proveedor de IA.

Nombre sugerido del comando:

pes

Comandos iniciales:

pes create
pes validate
pes audit
pes update
pes doctor
pes standards
pes info

## 4.1 Create

Permitir generar proyectos nuevos.

Ejemplos:

pes create

pes create --stack dotnet-angular --name MyProduct

pes create --stack dotnet-api --name MyApi

pes create --stack angular --name MyFrontend

La CLI debe permitir elegir:

- Stack.
- Lenguaje.
- Arquitectura.
- Tipo de aplicación.
- Testing Strategy.
- CI/CD Provider.
- AI Agent Compatibility.
- Security Profile.
- Quality Profile.

Evitar formularios excesivamente largos.

Ofrecer defaults inteligentes.

## 4.2 Validate

Verificar que un proyecto cumple los estándares de PES.

Debe ejecutar validaciones reales y devolver:

- Errores.
- Warnings.
- Standards Passed.
- Standards Failed.
- Exemptions.
- Suggested Fixes.

## 4.3 Audit

Realizar auditorías técnicas por alcance:

- Proyecto completo.
- Módulo.
- Directorio.
- Archivo.
- Categoría específica.

Evitar escanear todo el repositorio cuando la tarea solo necesita revisar un módulo.

## 4.4 Update

Permitir actualizar los estándares de proyectos existentes.

Debe detectar:

- Versión instalada.
- Cambios disponibles.
- Breaking Changes.
- Reglas nuevas.
- Reglas eliminadas.
- Cambios en configuraciones.

Nunca actualizar destructivamente sin mostrar previamente el impacto.

## 4.5 Doctor

Diagnosticar:

- Dependencias.
- Herramientas instaladas.
- Versiones incompatibles.
- Configuraciones faltantes.
- Integración CI.
- Integración con agentes.
- Problemas de configuración.

---

# 5. UNIVERSAL AI AGENT COMPATIBILITY

Esta sección es crítica.

PES debe funcionar con cualquier agente AI y no depender de Claude Code, Codex u OpenCode.

Diseña una capa de compatibilidad basada en estándares abiertos y formatos portables.

Investiga:

- AGENTS.md.
- CLAUDE.md.
- Cursor Rules.
- GitHub Copilot Instructions.
- OpenCode Configuration.
- MCP.
- Agent Skills.
- Tool Calling.
- CLI Interfaces.

No asumas que todos los agentes soportan las mismas funcionalidades.

## 5.1 Canonical Agent Instructions

Crear una fuente central de instrucciones.

Desde ella generar o distribuir los formatos específicos necesarios.

Evitar mantener manualmente cinco versiones diferentes del mismo estándar.

## 5.2 Agent Skills

Crear skills reutilizables para:

- Architecture Design.
- Feature Development.
- Code Review.
- Backend Engineering.
- Frontend Engineering.
- Performance Analysis.
- Security Audit.
- Testing.
- Refactoring.
- Documentation.
- Database Engineering.

Las skills deben tener responsabilidades pequeñas y específicas.

No cargar todas automáticamente.

## 5.3 Agent Execution Protocol

Definir un protocolo universal:

1. Identificar la tarea.
2. Obtener contexto relevante.
3. Consultar estándares aplicables.
4. Analizar el código existente.
5. Formular un plan.
6. Implementar.
7. Ejecutar validaciones.
8. Revisar el diff.
9. Reportar resultados.

El agente no puede declarar completada una tarea basándose únicamente en su propia evaluación.

Debe aportar resultados verificables.

## 5.4 Agent Independence

Ningún estándar crítico debe depender de una funcionalidad exclusiva de un proveedor.

Si un agente no soporta skills, debe poder utilizar las instrucciones y comandos de validación equivalentes.

Si no soporta MCP, debe poder utilizar CLI.

Si no soporta subagentes, debe poder trabajar secuencialmente.

---

# 6. CONTEXT ENGINEERING — TOKEN OPTIMIZATION

Una de las prioridades de PES es reducir el consumo innecesario de tokens.

No quiero que cada agente lea todo el repositorio antes de realizar una tarea.

Diseña un sistema de Context Engineering.

## 6.1 Progressive Disclosure

Implementar:

- Global Instructions mínimas.
- Project Instructions.
- Module Instructions.
- Task-Specific Context.
- On-Demand Skills.
- Architecture References.
- Relevant Code Retrieval.

Cada agente debe obtener solamente lo necesario.

## 6.2 Repository Mapping

Investigar herramientas como:

- Tree-sitter.
- ast-grep.
- ripgrep.
- Aider Repository Map.
- Language Server Protocol.
- Symbol Indexing.

Crear mapas de repositorio que permitan identificar:

- Módulos.
- Clases.
- Interfaces.
- Métodos.
- Dependencias.
- Endpoints.
- Componentes.
- Relaciones arquitectónicas.

Preferir búsqueda estructural y recuperación selectiva antes que leer grandes cantidades de código.

## 6.3 Task Context Builder

Diseñar un mecanismo para preparar el contexto de una tarea.

Debe identificar:

- Archivos relevantes.
- Dependencias.
- Contratos.
- Tests afectados.
- Estándares aplicables.
- Documentación necesaria.
- Restricciones.

No inventar contexto ni asumir que los archivos identificados son suficientes sin comprobarlo.

## 6.4 Context Caching

Evaluar las funcionalidades de prompt caching ofrecidas por diferentes proveedores.

Separar:

- Contexto estático.
- Contexto semiestático.
- Contexto dinámico.
- Contexto específico de tarea.

No asumir que todos los proveedores soportan caching ni que todos cobran igual.

## 6.5 Token Metrics

Medir:

- Input Tokens.
- Output Tokens.
- Cached Tokens.
- Cost.
- Tool Calls.
- Context Size.
- Retries.
- Task Duration.
- Human Interventions.
- Accepted PRs.
- Rework.

Crear métricas comparables entre proveedores cuando los datos estén disponibles.

Nunca inventar costes o estimaciones presentándolos como mediciones reales.

## 6.6 Context Efficiency

Priorizar:

- Resúmenes estructurados.
- Referencias a documentos centrales.
- Recuperación selectiva.
- Eliminación de duplicaciones.
- Instrucciones compactas.
- Reutilización de contexto estable.

No comprimir tanto el contexto que se pierdan restricciones importantes.

La calidad es más importante que minimizar tokens a cualquier precio.

---

# 7. SPEC-DRIVEN DEVELOPMENT

Implementar un flujo opcional de desarrollo basado en especificaciones.

Antes de implementar una funcionalidad compleja, definir:

- Problem Statement.
- Business Requirements.
- Functional Requirements.
- Non-Functional Requirements.
- Acceptance Criteria.
- Technical Constraints.
- API Contracts.
- Data Models.
- Security Requirements.
- Test Scenarios.

La especificación debe tener suficiente detalle para orientar al agente sin convertirse en documentación burocrática.

Diferenciar:

- Features.
- Bugs.
- Refactoring.
- Architecture Improvements.
- Migrations.
- Technical Debt.

Cada tipo de trabajo debe tener su propio flujo de validación.

---

# 8. TESTING, EVALUATION & QUALITY GATES

Crear un sistema de evaluación que mida tanto el código como la calidad de los agentes.

## 8.1 Testing Standards

Configurar estrategias de testing por ecosistema.

No imponer el mismo porcentaje de cobertura a todos los proyectos.

Priorizar comportamiento crítico, regresiones y contratos.

## 8.2 Architecture Tests

Permitir definir reglas como:

- Domain no depende de Infrastructure.
- Controllers no contienen lógica de negocio.
- Los módulos no acceden directamente a bases de datos ajenas.
- Los componentes frontend no duplican responsabilidades.
- Las dependencias respetan los límites establecidos.

## 8.3 AI Evals

Crear un conjunto de tareas de referencia.

Evaluar si los agentes:

- Respetan estándares.
- Resuelven problemas correctamente.
- Evitan regresiones.
- Mantienen compatibilidad.
- Producen implementaciones mantenibles.
- Consumen recursos razonablemente.

## 8.4 Quality Gates

Definir controles antes de integrar cambios:

- Build.
- Static Analysis.
- Architecture Tests.
- Security Checks.
- Relevant Tests.
- Contract Validation.
- Diff Review.

Separar validaciones rápidas durante desarrollo de validaciones completas antes de integración.

---

# 9. SOFTWARE ARCHITECTURE & DOCUMENTATION SYSTEM

Implementar soporte para:

- C4 Model.
- Architecture Decision Records.
- Dependency Graphs.
- Module Boundaries.
- API Contracts.
- Data Flow.
- Integration Maps.

Crear ADRs cuando exista una decisión arquitectónica relevante.

Cada proyecto debe poder documentar sus decisiones sin duplicar todos los estándares centrales de PES.

Los proyectos pueden desviarse de los defaults, pero deben documentar las razones.

---

# 10. SECURITY & DEPENDENCY GOVERNANCE

Crear un sistema de gobernanza para:

- Dependency Updates.
- Vulnerability Scanning.
- License Compliance.
- Secret Detection.
- SBOM.
- Supply Chain Security.
- Container Security.
- Static Application Security Testing.

Evaluar herramientas según tecnología y coste.

Diferenciar vulnerabilidades críticas de advertencias de bajo impacto.

No introducir herramientas redundantes.

---

# 11. OBSERVABILITY & PERFORMANCE

Incorporar estándares de observabilidad.

Evaluar:

- OpenTelemetry.
- Sentry.
- Prometheus.
- Grafana.
- Structured Logging.
- Distributed Tracing.
- Metrics.
- Performance Profiling.

Definir perfiles configurables:

- Development.
- Production.
- High Performance.
- High Reliability.

No obligar a instalar toda la infraestructura de observabilidad en aplicaciones pequeñas.

---

# 12. VERSIONING & STANDARD GOVERNANCE

PES debe evolucionar sin romper todos los proyectos existentes.

Implementar versionado semántico:

- MAJOR: cambios incompatibles.
- MINOR: nuevos estándares y capacidades compatibles.
- PATCH: correcciones y mejoras compatibles.

Cada proyecto debe registrar:

- PES Version.
- Template Version.
- Standards Version.
- Ecosystem Plugin Version.
- Agent Integration Version.

## Update Strategy

Permitir:

- Ver diferencias entre versiones.
- Actualizar selectivamente.
- Detectar incompatibilidades.
- Ejecutar migraciones.
- Mantener excepciones justificadas.

No modificar automáticamente decisiones arquitectónicas particulares de un proyecto.

## Standard Governance

Toda regla nueva debe pasar por:

1. Justificación.
2. Clasificación.
3. Evaluación de impacto.
4. Definición de enforcement.
5. Test de la regla.
6. Documentación.
7. Publicación de versión.

---

# 13. CONTINUOUS IMPROVEMENT — SELF-IMPROVING ENGINEERING SYSTEM

PES debe aprender de los problemas recurrentes.

Cuando se detecte una mala práctica:

1. Identificar la causa raíz.
2. Comprobar si existe un estándar relacionado.
3. Determinar si el estándar es incorrecto, incompleto o no está siendo aplicado.
4. Identificar el mecanismo de prevención más adecuado.
5. Crear o actualizar el enforcement.
6. Agregar una prueba de regresión para la regla cuando corresponda.
7. Actualizar documentación y skills.
8. Publicar la mejora en una versión nueva.

Cada problema solucionado debe convertirse en una oportunidad para mejorar los proyectos futuros.

No convertir automáticamente cada sugerencia de un agente en una regla global.

Las nuevas reglas deben evitar falsos positivos y ser evaluadas antes de convertirse en obligatorias.

---

# 14. MULTI-REPOSITORY & PARALLEL DEVELOPMENT

Diseñar PES considerando que un mismo producto puede utilizar múltiples repositorios.

Debe permitir:

- Frontend + Backend.
- Shared Libraries.
- Microservices.
- Multiple Databases.
- Shared Contracts.
- Multiple Deployment Targets.

Los agentes deben comprender las relaciones entre repositorios sin tener que indexar todos sus archivos en cada tarea.

Evaluar compatibilidad con Git Worktrees y trabajo paralelo.

Cada tarea debe poder identificar sus repositorios afectados, ramas y dependencias.

No imponer un único modelo de branching.

---

# 15. PROJECT PROFILES

Crear perfiles de proyecto configurables.

Ejemplos:

- Minimal API.
- Modular Monolith.
- Enterprise Application.
- SaaS.
- Microservices.
- CLI.
- Worker Service.
- Frontend Application.
- Fullstack Application.
- Data Processing.

Cada perfil define:

- Arquitectura recomendada.
- Estándares obligatorios.
- Estándares opcionales.
- Tooling.
- Testing Strategy.
- Security Profile.
- Performance Profile.
- Documentation Requirements.
- Agent Context.

El perfil debe evitar que proyectos pequeños hereden complejidad empresarial innecesaria.

---

# 16. DEVELOPER EXPERIENCE

PES debe ser fácil de instalar y utilizar.

Priorizar:

- CLI.
- Templates.
- Automatización.
- Configuración centralizada.
- Buenas experiencias de error.
- Documentación clara.
- Defaults inteligentes.

No construir un dashboard web salvo que exista una necesidad demostrable.

La primera versión debe ser funcional desde terminal y funcionar en Windows, Linux y macOS.

---

# 17. TESTING DEL PROPIO PES

El sistema también debe tener estándares de calidad.

Incluir:

- Unit Tests.
- Integration Tests.
- CLI Tests.
- Template Generation Tests.
- Plugin Compatibility Tests.
- Migration Tests.
- Regression Tests.
- Cross-Platform Tests.

Verificar que un proyecto generado realmente compile y supere las validaciones.

No basta con comprobar que se generaron los archivos esperados.

---

# 18. EXECUTION STRATEGY

No intentes implementar todo simultáneamente.

Trabaja por fases.

## PHASE 0 — Research & Discovery

Investiga herramientas, estándares, proyectos similares y mejores prácticas.

Evalúa:

- Nx.
- Backstage.
- .NET Templates.
- GitHub Spec Kit.
- OpenTelemetry.
- ESLint.
- Roslyn.
- ArchUnitNET.
- NetArchTest.
- Tree-sitter.
- ast-grep.
- Agent Skills.
- AGENTS.md.

No agregues una herramienta simplemente porque existe.

Para cada herramienta considera:

- Problema que resuelve.
- Alternativas.
- Coste.
- Mantenimiento.
- Compatibilidad.
- Complejidad.
- Beneficio real.

## PHASE 1 — System Architecture

Diseña la arquitectura de PES.

Entrega:

- Component Diagram.
- Module Boundaries.
- Plugin Architecture.
- Standards Schema.
- CLI Architecture.
- Agent Compatibility Architecture.
- Versioning Strategy.
- Repository Structure.

## PHASE 2 — Core MVP

Implementa primero:

1. Standards Registry.
2. .NET Ecosystem Plugin.
3. Angular Ecosystem Plugin.
4. Project Profiles.
5. Basic Templates.
6. CLI Create.
7. CLI Validate.
8. Shared AI Instructions.
9. Initial Static Enforcement.
10. Automated Testing.

## PHASE 3 — AI Engineering

Implementa:

- Agent Instructions Generator.
- Portable Skills.
- Context Builder.
- Repository Mapping.
- Task Context.
- Validation Protocol.
- Token Metrics cuando las APIs lo permitan.

## PHASE 4 — Advanced Governance

Implementa:

- Standards Versioning.
- Update Mechanism.
- Migration Support.
- Architecture Tests.
- Security Checks.
- Quality Gates.
- Evals.

## PHASE 5 — Expansion

Agregar ecosistemas según demanda real.

No desarrollar todos los plugins antes de validar la arquitectura con los primeros.

---

# 19. DEVELOPMENT RULES FOR THE IMPLEMENTING AGENT

Durante la construcción de PES:

- Sigue las mejores prácticas del lenguaje utilizado.
- Mantén separación clara entre módulos.
- Evita acoplamiento innecesario.
- Evita duplicación.
- Escribe tests relevantes.
- Documenta decisiones arquitectónicas.
- No introduzcas dependencias sin justificación.
- No inventes APIs o funcionalidades de herramientas.
- Consulta documentación oficial cuando haya dudas.
- No uses código ficticio como implementación final.
- No dejes TODOs críticos sin resolver.
- No declares funcionalidades terminadas sin validarlas.
- Mantén compatibilidad multiplataforma.
- Prioriza código sencillo, explícito y mantenible.

No hagas una implementación monolítica de la CLI.

No construyas una plataforma excesivamente abstracta para soportar tecnologías que todavía no utilizamos.

---

# 20. DELIVERABLES

Al finalizar cada fase entrega:

1. Arquitectura implementada.
2. Estructura de archivos.
3. Funcionalidades completadas.
4. Estándares incorporados.
5. Herramientas integradas.
6. Tests ejecutados.
7. Resultados reales.
8. Problemas encontrados.
9. Decisiones arquitectónicas.
10. Siguiente fase recomendada.

Mantén un archivo central de progreso para poder continuar en futuras sesiones sin volver a investigar todo.

---

# 21. FIRST ACTION — START HERE

No empieces escribiendo código inmediatamente.

Primero:

1. Comprende completamente esta visión.
2. Investiga las herramientas y alternativas existentes.
3. Identifica qué componentes podemos reutilizar en lugar de construir desde cero.
4. Propón una arquitectura modular.
5. Define un MVP realista.
6. Identifica riesgos técnicos.
7. Define cómo medir el éxito.
8. Presenta un plan de implementación por fases.

No implementes todavía cambios estructurales sin presentar el diseño y sus justificaciones.

Sin embargo, no conviertas el descubrimiento en una investigación interminable: prioriza decisiones que permitan construir y validar un MVP.

**OBJETIVO FINAL:**

Construir un sistema de ingeniería personal, independiente de proveedores de IA, que permita que cualquier proyecto nuevo nazca con estándares profesionales, arquitectura apropiada, controles automáticos, seguridad, testing, documentación y agentes AI correctamente contextualizados.

PES debe mejorar con cada proyecto, cada auditoría y cada problema resuelto.

La calidad no debe depender de recordar instrucciones. Debe estar incorporada en el propio sistema de desarrollo.