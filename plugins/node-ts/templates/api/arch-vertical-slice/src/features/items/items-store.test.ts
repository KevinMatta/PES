import { describe, expect, it } from 'vitest';
import { createInMemoryItemsStore } from './items-store.ts';

describe('in-memory items store', () => {
  it('rejects a duplicate name case-insensitively', async () => {
    const store = createInMemoryItemsStore();
    await store.add({ name: 'Widget', quantity: 1 });

    expect(await store.add({ name: 'widget', quantity: 2 })).toBe('duplicate');
  });

  it('pages results and reports the total', async () => {
    const store = createInMemoryItemsStore(() => new Date('2026-01-01T00:00:00.000Z'));
    for (const name of ['a', 'b', 'c']) {
      await store.add({ name, quantity: 1 });
    }

    const page = await store.list(2, 1);

    expect(page.items.map((item) => item.name)).toEqual(['b', 'c']);
    expect(page.total).toBe(3);
  });

  it('honours an already aborted signal', async () => {
    const store = createInMemoryItemsStore();

    await expect(store.find('x', AbortSignal.abort())).rejects.toThrow();
  });
});
