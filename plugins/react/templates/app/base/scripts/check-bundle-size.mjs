// PES PERF-006: fail the build when the production bundle exceeds its budget.
// Reads the Vite manifest (build.manifest = true) and measures gzip sizes:
//   - initial load = entry chunks plus their static imports and CSS
//   - every lazy chunk is checked on its own
// Usage: node scripts/check-bundle-size.mjs [outDir]   (default: dist)
import { existsSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { gzipSync } from 'node:zlib';

const BUDGET_KB = { initialJs: 150, initialCss: 20, lazyChunk: 80 };

const outDir = process.argv[2] ?? 'dist';
const manifestPath = path.join(outDir, '.vite', 'manifest.json');

function fail(message) {
  process.stderr.write(`bundle budget: ${message}\n`);
  process.exit(1);
}

if (!existsSync(manifestPath)) {
  fail(
    `${manifestPath} not found. Set build.manifest = true in the Vite config and run the build first.`,
  );
}

const manifest = JSON.parse(readFileSync(manifestPath, 'utf8'));
const gzipKb = (file) => gzipSync(readFileSync(path.join(outDir, file))).length / 1024;

const initial = new Set();
function collect(key) {
  const chunk = manifest[key];
  if (chunk === undefined || initial.has(key)) {
    return;
  }
  initial.add(key);
  (chunk.imports ?? []).forEach(collect);
}
Object.entries(manifest)
  .filter(([, chunk]) => chunk.isEntry === true)
  .forEach(([key]) => collect(key));

const initialChunks = [...initial].map((key) => manifest[key]);
const initialJs = initialChunks.reduce((sum, chunk) => sum + gzipKb(chunk.file), 0);
const initialCss = initialChunks
  .flatMap((chunk) => chunk.css ?? [])
  .reduce((sum, file) => sum + gzipKb(file), 0);

const problems = [];
const report = (label, size, limit) => {
  process.stdout.write(
    `bundle budget: ${label} ${size.toFixed(1)} kB gzip (limit ${String(limit)} kB)\n`,
  );
  if (size > limit) {
    problems.push(`${label} is ${size.toFixed(1)} kB gzip, over the ${String(limit)} kB limit`);
  }
};

report('initial JS', initialJs, BUDGET_KB.initialJs);
report('initial CSS', initialCss, BUDGET_KB.initialCss);
Object.entries(manifest)
  .filter(([key, chunk]) => !initial.has(key) && chunk.file.endsWith('.js'))
  .forEach(([key, chunk]) => report(`lazy chunk ${key}`, gzipKb(chunk.file), BUDGET_KB.lazyChunk));

if (problems.length > 0) {
  fail(
    `${problems.join('; ')}. Lazy-load routes, drop or replace heavy dependencies; do not raise the limits without an ADR.`,
  );
}
