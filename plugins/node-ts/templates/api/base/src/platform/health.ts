import { z } from 'zod';
import type { App } from './types.ts';

/** Liveness endpoint (OBS-002). Public on purpose: orchestrators call it without credentials. */
export function registerHealthRoutes(app: App): void {
  app.get(
    '/health',
    {
      config: { public: true },
      schema: {
        tags: ['operations'],
        summary: 'Liveness probe',
        response: { 200: z.object({ status: z.literal('ok') }) },
      },
    },
    () => ({ status: 'ok' as const }),
  );
  app.get('/openapi.json', { config: { public: true }, schema: { hide: true } }, () =>
    app.swagger(),
  );
}
