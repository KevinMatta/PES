import react from '@vitejs/plugin-react';
import { defineConfig } from 'vitest/config';

// `build.manifest` feeds scripts/check-bundle-size.mjs (PES PERF-006: bundle budget).
export default defineConfig({
  plugins: [react()],
  build: { manifest: true },
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/test/setup.ts'],
    include: ['src/**/*.test.{ts,tsx}'],
    restoreMocks: true,
    unstubGlobals: true,
  },
});
