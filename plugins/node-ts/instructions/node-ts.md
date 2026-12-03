## Node.js + TypeScript
- Run in the project directory: `npm run lint` (zero warnings), `npm run typecheck`, `npm test` (Vitest, single run), `npm run build`, `npm run format:check` (fix with `npm run format`), `npm run audit`. Add dependencies with `npm install --save-exact` only when justified; commit `package-lock.json`.
- ESM with NodeNext: relative imports include the `.ts` extension (`import { x } from './x.ts'`); `tsc` rewrites them in `dist/`. Only erasable syntax (no `enum`, namespaces, parameter properties); use `import type` for types.
- TypeScript is `strict` plus `noUncheckedIndexedAccess` and `exactOptionalPropertyTypes`; never use `any` (use `unknown` and narrow or parse with zod). Validate every external input (env, HTTP, queue message, argv) at the boundary.
- Read `process.env` only in `src/main.ts`; never call `process.exit` in library code (set `process.exitCode`). No `console.*`: use the logger (api, worker) or the output module (cli). No `eval`/`new Function`.
- Respect ESLint limits instead of raising them: complexity 10, depth 3, 4 params, 60 lines per function, 400 per file, no import cycles, layer boundaries in `eslint.boundaries.js` (api).
- Tests are `src/**/*.test.ts` next to the code, import from `vitest` explicitly, assert behaviour, and use no real timers, clock or network (inject fakes; `AbortSignal` for cancellation).
- API: new routes need a zod `schema` (body/params/query/response); routes are protected unless `config: { public: true }`; errors are thrown as `HttpProblem`.
