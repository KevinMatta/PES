import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// `build.manifest` feeds scripts/check-bundle-size.mjs (PES PERF-006: bundle budget).
export default defineConfig({
  plugins: [react()],
  build: { manifest: true },
  server: { proxy: { '/api': 'http://localhost:4310' } },
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    include: ['src/**/*.test.{ts,tsx}'],
    restoreMocks: true,
    unstubGlobals: true,
    // `branches` is the floor for edge cases: an untested error path fails the run.
    coverage: {
      provider: 'v8',
      include: ['src/**/*.{ts,tsx}'],
      exclude: ['src/main.tsx', 'src/test/**', 'src/**/*.test.{ts,tsx}', 'src/vite-env.d.ts'],
      reporter: ['text-summary', 'text'],
      thresholds: { branches: 90, functions: 90, lines: 90, statements: 90 },
    },
  },
});
