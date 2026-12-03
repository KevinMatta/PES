import { createServer } from 'node:http';
import type { AddressInfo } from 'node:net';
import { afterEach, describe, expect, it } from 'vitest';
import { fetchWithTimeout } from './outbound.ts';

const servers: ReturnType<typeof createServer>[] = [];

function closeServer(server: ReturnType<typeof createServer>): Promise<void> {
  return new Promise<void>((resolve) => {
    server.close(() => {
      resolve();
    });
  });
}

afterEach(async () => {
  await Promise.all(servers.splice(0).map(closeServer));
});

async function listen(handler: Parameters<typeof createServer>[1]): Promise<string> {
  const server = createServer(handler);
  servers.push(server);
  await new Promise<void>((resolve) => {
    server.listen(0, '127.0.0.1', resolve);
  });
  return `http://127.0.0.1:${String((server.address() as AddressInfo).port)}`;
}

describe('fetchWithTimeout', () => {
  it('returns the response of a fast dependency', async () => {
    const url = await listen((_request, response) => response.end('ok'));

    const response = await fetchWithTimeout(url);

    expect(await response.text()).toBe('ok');
  });

  it('aborts when the dependency never answers within the timeout', async () => {
    const url = await listen(() => undefined);

    await expect(fetchWithTimeout(url, { timeoutMs: 50 })).rejects.toThrow();
  });

  it('aborts immediately when the caller already cancelled', async () => {
    const url = await listen((_request, response) => response.end('ok'));

    await expect(fetchWithTimeout(url, { signal: AbortSignal.abort() })).rejects.toThrow();
  });
});
