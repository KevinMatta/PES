import vue from '@vitejs/plugin-vue';
import { defineConfig } from 'vitest/config';

// `build.manifest` feeds scripts/check-bundle-size.mjs (PES PERF-006: bundle budget).
export default defineConfig({
  plugins: [vue()],
  build: { manifest: true },
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.ts'],
    restoreMocks: true,
    unstubGlobals: true,
  },
});
