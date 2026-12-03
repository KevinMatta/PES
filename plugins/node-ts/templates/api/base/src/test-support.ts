import { buildApp } from './app.ts';
import type { AppConfig } from './platform/config.ts';
import type { App } from './platform/types.ts';

export const TEST_TOKEN = 'test-token';
export const AUTH = { authorization: `Bearer ${TEST_TOKEN}` } as const;

export function testConfig(overrides: Partial<AppConfig> = {}): AppConfig {
  return {
    host: '127.0.0.1',
    port: 0,
    logLevel: 'silent',
    apiTokens: [TEST_TOKEN],
    rateLimit: { max: 1000, windowMs: 60_000 },
    ...overrides,
  };
}

/** A fully wired app that has not been started; `extend` may add test-only routes before it is sealed. */
export async function createTestApp(
  overrides: Partial<AppConfig> = {},
  extend: (app: App) => void = () => undefined,
): Promise<App> {
  const app = await buildApp({ config: testConfig(overrides) });
  extend(app);
  await app.ready();
  return app;
}
