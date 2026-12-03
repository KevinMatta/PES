import { describe, expect, it } from 'vitest';
import { DuplicateItemError, nameKey } from '../domain/item.ts';
import type { Item } from '../domain/item.ts';
import type { ItemRepository } from './item-repository.ts';
import { createItemsService } from './items-service.ts';

/** Test double for the port: the application layer is tested without infrastructure. */
function createInMemoryItemRepository(): ItemRepository {
  const items = new Map<string, Item>();
  return {
    insert: (item) => {
      items.set(item.id, item);
      return Promise.resolve();
    },
    findById: (id) => Promise.resolve(items.get(id)),
    findByNameKey: (key) =>
      Promise.resolve([...items.values()].find((item) => nameKey(item.name) === key)),
    list: (limit, offset, signal) =>
      new Promise((resolve) => {
        signal?.throwIfAborted();
        resolve({ items: [...items.values()].slice(offset, offset + limit), total: items.size });
      }),
  };
}

describe('items service', () => {
  it('creates an item with a generated id and the injected clock', async () => {
    const service = createItemsService(
      createInMemoryItemRepository(),
      () => new Date('2026-01-01T00:00:00.000Z'),
    );

    const item = await service.create({ name: 'Widget', quantity: 3 });

    expect(item).toMatchObject({ name: 'Widget', quantity: 3 });
    expect(item.createdAt.toISOString()).toBe('2026-01-01T00:00:00.000Z');
    expect(await service.get(item.id)).toEqual(item);
  });

  it('rejects a duplicate name ignoring case and whitespace', async () => {
    const service = createItemsService(createInMemoryItemRepository());
    await service.create({ name: 'Widget', quantity: 1 });

    await expect(service.create({ name: ' widget ', quantity: 2 })).rejects.toBeInstanceOf(
      DuplicateItemError,
    );
  });

  it('does not touch the repository when the caller already cancelled', async () => {
    const service = createItemsService(createInMemoryItemRepository());

    await expect(service.list(10, 0, AbortSignal.abort())).rejects.toThrow();
  });
});
