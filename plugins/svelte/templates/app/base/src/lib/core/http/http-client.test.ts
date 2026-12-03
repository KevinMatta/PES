import { describe, expect, it, vi } from 'vitest';

import { ApiError, onApiError, request, toUserMessage } from './http-client';

function respond(body: unknown, status = 200): Response {
  return new Response(JSON.stringify(body), { status });
}

const parseNumber = (data: unknown): number => {
  if (typeof data !== 'number') {
    throw new TypeError('not a number');
  }
  return data;
};

describe('request', () => {
  it('returns the parsed JSON body of a successful call', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(respond(42)));

    await expect(request('/answer', parseNumber)).resolves.toBe(42);
    expect(fetch).toHaveBeenCalledWith('/api/answer', expect.objectContaining({ method: 'GET' }));
  });

  it('sends a JSON body with the right header', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(respond(1)));

    await request('/answer', parseNumber, { method: 'POST', body: { a: 1 } });

    expect(fetch).toHaveBeenCalledWith(
      '/api/answer',
      expect.objectContaining({
        method: 'POST',
        body: '{"a":1}',
        headers: { 'Content-Type': 'application/json' },
      }),
    );
  });

  it('reports an HTTP failure to listeners and rejects with an ApiError', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(respond({}, 404)));
    const listener = vi.fn();
    const unsubscribe = onApiError(listener);

    await expect(request('/missing', parseNumber)).rejects.toMatchObject({ status: 404 });
    unsubscribe();

    expect(listener).toHaveBeenCalledTimes(1);
    expect(listener.mock.calls[0]?.[0]).toBeInstanceOf(ApiError);
  });

  it('maps a network failure to status 0', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('failed to fetch')));

    await expect(request('/x', parseNumber)).rejects.toMatchObject({ status: 0 });
  });

  it('rejects a response that does not match the expected shape', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(respond('nope')));

    await expect(request('/x', parseNumber)).rejects.toMatchObject({ status: 502 });
  });
});

describe('toUserMessage', () => {
  it('uses specific text for known statuses and a generic one otherwise', () => {
    expect(toUserMessage(401)).toMatch(/session/i);
    expect(toUserMessage(503)).toMatch(/server failed/i);
    expect(toUserMessage(418)).toBe('The request could not be completed.');
  });
});
