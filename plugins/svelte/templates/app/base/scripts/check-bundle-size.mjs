// PES PERF-006: fail the build when the production bundle exceeds its budget.
// Works on the static output of adapter-static (build/) and measures gzip sizes:
//   - initial load = everything index.html preloads (start/app entries, root layout, shared chunks) plus all CSS
//   - every other JavaScript chunk (lazy route nodes and their private chunks) is checked on its own
// Usage: node scripts/check-bundle-size.mjs [outDir]   (default: build)
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';
import { gzipSync } from 'node:zlib';

const BUDGET_KB = { initialJs: 80, initialCss: 20, lazyChunk: 60 };

const outDir = process.argv[2] ?? 'build';
const htmlPath = path.join(outDir, 'index.html');

function fail(message) {
  process.stderr.write(`bundle budget: ${message}\n`);
  process.exit(1);
}

if (!existsSync(htmlPath)) {
  fail(
    `${htmlPath} not found. Use adapter-static with fallback 'index.html' and run the build first.`,
  );
}

const gzipKb = (file) => gzipSync(readFileSync(path.join(outDir, file))).length / 1024;
const html = readFileSync(htmlPath, 'utf8');
const hrefs = (pattern) => [...html.matchAll(pattern)].map((match) => match[1].replace(/^\//, ''));

const initialJsFiles = new Set([
  ...hrefs(/rel="modulepreload"[^>]*href="([^"]+\.js)"/g),
  ...hrefs(/href="([^"]+\.js)"[^>]*rel="modulepreload"/g),
  ...hrefs(/import\("([^"]+\.js)"\)/g),
]);

function listFiles(dir, extension) {
  return readdirSync(path.join(outDir, dir), { withFileTypes: true }).flatMap((entry) => {
    const relative = path.posix.join(dir, entry.name);
    if (entry.isDirectory()) {
      return listFiles(relative, extension);
    }
    return relative.endsWith(extension) ? [relative] : [];
  });
}

const problems = [];
const report = (label, size, limit) => {
  process.stdout.write(
    `bundle budget: ${label} ${size.toFixed(1)} kB gzip (limit ${String(limit)} kB)\n`,
  );
  if (size > limit) {
    problems.push(`${label} is ${size.toFixed(1)} kB gzip, over the ${String(limit)} kB limit`);
  }
};

report(
  'initial JS',
  [...initialJsFiles].reduce((sum, file) => sum + gzipKb(file), 0),
  BUDGET_KB.initialJs,
);
report(
  'CSS (all of it counts as initial)',
  listFiles('_app', '.css').reduce((sum, file) => sum + gzipKb(file), 0),
  BUDGET_KB.initialCss,
);
listFiles('_app', '.js')
  .filter((file) => !initialJsFiles.has(file))
  .forEach((file) => report(`lazy chunk ${file}`, gzipKb(file), BUDGET_KB.lazyChunk));

if (problems.length > 0) {
  fail(
    `${problems.join('; ')}. Lazy-load routes, drop or replace heavy dependencies; do not raise the limits without an ADR.`,
  );
}
