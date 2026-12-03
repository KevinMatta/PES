import type { AddressInfo } from 'node:net';
import { describe, expect, it } from 'vitest';
import { createHealthServer } from './health.ts';
import type { HealthState } from './health.ts';

async function withServer(
  state: HealthState,
  check: (base: string) => Promise<void>,
): Promise<void> {
  const server = createHealthServer(state);
  await new Promise<void>((resolve) => {
    server.listen(0, '127.0.0.1', resolve);
  });
  try {
    await check(`http://127.0.0.1:${String((server.address() as AddressInfo).port)}`);
  } finally {
    await new Promise<void>((resolve) => {
      server.close(() => {
        resolve();
      });
    });
  }
}

describe('health server', () => {
  it('reports ok, then 503 while draining', async () => {
    const state: HealthState = { draining: false };

    await withServer(state, async (base) => {
      expect((await fetch(`${base}/healthz`)).status).toBe(200);
      state.draining = true;
      const draining = await fetch(`${base}/healthz`);
      expect(draining.status).toBe(503);
      expect(await draining.json()).toEqual({ status: 'draining' });
    });
  });
});
