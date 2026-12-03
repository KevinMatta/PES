import { afterEach, describe, expect, it } from 'vitest';
import type { App } from './platform/types.ts';
import { AUTH, createTestApp } from './test-support.ts';

let app: App;
afterEach(async () => {
  await app.close();
});

async function create(name: string, quantity = 1) {
  return app.inject({ method: 'POST', url: '/items', headers: AUTH, payload: { name, quantity } });
}

describe('items API', () => {
  it('creates an item and returns it with a Location header', async () => {
    app = await createTestApp();

    const response = await create('  Widget  ', 3);
    const item = response.json<{ id: string; name: string; quantity: number }>();

    expect(response.statusCode).toBe(201);
    expect(response.headers.location).toBe(`/items/${item.id}`);
    expect(item).toMatchObject({ name: 'Widget', quantity: 3 });
  });

  it('reads back a created item', async () => {
    app = await createTestApp();
    const { id } = (await create('Widget')).json<{ id: string }>();

    const response = await app.inject({ method: 'GET', url: `/items/${id}`, headers: AUTH });

    expect(response.statusCode).toBe(200);
    expect(response.json()).toMatchObject({ id, name: 'Widget' });
  });

  it('answers 404 problem for an unknown id and 400 for a malformed one', async () => {
    app = await createTestApp();

    const missing = await app.inject({
      method: 'GET',
      url: '/items/6f1c4a52-6c0e-4f4e-9d1a-2f0f6d1b7a10',
      headers: AUTH,
    });
    const malformed = await app.inject({ method: 'GET', url: '/items/not-a-uuid', headers: AUTH });

    expect(missing.statusCode).toBe(404);
    expect(missing.headers['content-type']).toContain('application/problem+json');
    expect(malformed.statusCode).toBe(400);
  });

  it('answers 409 when the name is taken', async () => {
    app = await createTestApp();
    await create('Widget');

    const response = await create('widget');

    expect(response.statusCode).toBe(409);
    expect(response.json()).toMatchObject({ status: 409, title: 'Conflict' });
  });

  it('paginates the list', async () => {
    app = await createTestApp();
    for (const name of ['a', 'b', 'c']) {
      await create(name);
    }

    const response = await app.inject({
      method: 'GET',
      url: '/items?limit=2&offset=1',
      headers: AUTH,
    });
    const page = response.json<{ items: { name: string }[]; total: number }>();

    expect(page.items.map((item) => item.name)).toEqual(['b', 'c']);
    expect(page.total).toBe(3);
  });

  it('rejects an out-of-range limit', async () => {
    app = await createTestApp();

    const response = await app.inject({ method: 'GET', url: '/items?limit=1000', headers: AUTH });

    expect(response.statusCode).toBe(400);
  });
});
