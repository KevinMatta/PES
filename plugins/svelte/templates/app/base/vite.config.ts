import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vitest/config';

// Static single-page app: every route is its own lazily loaded chunk (SvelteKit code-splits by route).
// `build.manifest` feeds scripts/check-bundle-size.mjs (PES PERF-006: bundle budget).
export default defineConfig(({ mode }) => ({
  plugins: [
    sveltekit({
      compilerOptions: {
        // Svelte 5 runes ($state/$derived/$effect = signals) everywhere except dependencies.
        runes: ({ filename }) =>
          filename.split(/[/\\]/).includes('node_modules') ? undefined : true,
      },
      adapter: adapter({ fallback: 'index.html' }),
    }),
  ],
  build: { manifest: true },
  resolve: mode === 'test' ? { conditions: ['browser'] } : {},
  test: {
    environment: 'jsdom',
    include: ['src/**/*.test.ts'],
    setupFiles: ['./src/test/setup.ts'],
    restoreMocks: true,
    unstubGlobals: true,
  },
}));
