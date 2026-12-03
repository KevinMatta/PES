import { afterEach, describe, expect, it } from 'vitest';
import type { App } from './platform/types.ts';
import { AUTH, createTestApp } from './test-support.ts';

let app: App;
afterEach(async () => {
  await app.close();
});

describe('health and documentation', () => {
  it('serves /health without credentials', async () => {
    app = await createTestApp();

    const response = await app.inject({ method: 'GET', url: '/health' });

    expect(response.statusCode).toBe(200);
    expect(response.json()).toEqual({ status: 'ok' });
  });

  it('publishes an OpenAPI 3.1 document that describes the items routes', async () => {
    app = await createTestApp();

    const response = await app.inject({ method: 'GET', url: '/openapi.json' });
    const document = response.json<{ openapi: string; paths: Record<string, unknown> }>();

    expect(document.openapi).toBe('3.1.0');
    expect(Object.keys(document.paths)).toEqual(expect.arrayContaining(['/health', '/items']));
  });
});

describe('deny-by-default authentication', () => {
  it.each([
    ['no credentials', {}],
    ['a wrong token', { authorization: 'Bearer nope' }],
    ['a non-bearer scheme', { authorization: 'Basic dGVzdDp0ZXN0' }],
  ])('answers 401 problem+json with %s', async (_label, headers) => {
    app = await createTestApp();

    const response = await app.inject({ method: 'GET', url: '/items', headers });

    expect(response.statusCode).toBe(401);
    expect(response.headers['content-type']).toContain('application/problem+json');
    expect(response.headers['www-authenticate']).toBe('Bearer');
  });

  it('denies everything when no token is configured', async () => {
    app = await createTestApp({ apiTokens: [] });

    const response = await app.inject({ method: 'GET', url: '/items', headers: AUTH });

    expect(response.statusCode).toBe(401);
  });

  it('does not reveal which routes exist to anonymous callers', async () => {
    app = await createTestApp();

    const response = await app.inject({ method: 'GET', url: '/admin' });

    expect(response.statusCode).toBe(401);
  });
});

describe('error contract (RFC 9457)', () => {
  it('answers unknown routes with a 404 problem for authenticated callers', async () => {
    app = await createTestApp();

    const response = await app.inject({ method: 'GET', url: '/nope', headers: AUTH });

    expect(response.statusCode).toBe(404);
    expect(response.json()).toMatchObject({ title: 'Not Found', status: 404, instance: '/nope' });
  });

  it('lists schema violations as a 400 problem', async () => {
    app = await createTestApp();

    const response = await app.inject({
      method: 'POST',
      url: '/items',
      headers: AUTH,
      payload: { name: '', quantity: -1 },
    });

    expect(response.statusCode).toBe(400);
    expect(response.headers['content-type']).toContain('application/problem+json');
    expect(response.json<{ errors: unknown[] }>().errors.length).toBeGreaterThan(0);
  });

  it('hides internals of unexpected errors', async () => {
    app = await createTestApp({}, (instance) => {
      instance.get('/boom', { config: { public: true } }, () => {
        throw new Error('database password is hunter2');
      });
    });

    const response = await app.inject({ method: 'GET', url: '/boom' });

    expect(response.statusCode).toBe(500);
    expect(response.body).not.toContain('hunter2');
  });
});

describe('security headers and rate limiting', () => {
  it('sets helmet headers and echoes the request id', async () => {
    app = await createTestApp();

    const response = await app.inject({
      method: 'GET',
      url: '/health',
      headers: { 'x-request-id': 'req-123' },
    });

    expect(response.headers['strict-transport-security']).toBeDefined();
    expect(response.headers['x-content-type-options']).toBe('nosniff');
    expect(response.headers['content-security-policy']).toContain("default-src 'none'");
    expect(response.headers['x-request-id']).toBe('req-123');
  });

  it('answers 429 once the limit is exceeded', async () => {
    app = await createTestApp({ rateLimit: { max: 2, windowMs: 60_000 } });

    const statuses: number[] = [];
    for (let attempt = 0; attempt < 3; attempt += 1) {
      statuses.push((await app.inject({ method: 'GET', url: '/health' })).statusCode);
    }

    expect(statuses).toEqual([200, 200, 429]);
  });
});
