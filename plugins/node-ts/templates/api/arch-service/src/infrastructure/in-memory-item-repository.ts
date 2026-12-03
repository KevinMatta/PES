import { nameKey } from '../domain/item.ts';
import type { Item } from '../domain/item.ts';
import type { ItemRepository } from '../application/item-repository.ts';

/** Runs `compute` unless the caller already cancelled; a rejected promise otherwise (PERF-010). */
function run<T>(signal: AbortSignal | undefined, compute: () => T): Promise<T> {
  return new Promise<T>((resolve) => {
    signal?.throwIfAborted();
    resolve(compute());
  });
}

/** Replace with a database adapter; the application layer only knows the ItemRepository port. */
export function createInMemoryItemRepository(): ItemRepository {
  const items = new Map<string, Item>();
  return {
    insert: (item, signal) =>
      run(signal, () => {
        items.set(item.id, item);
      }),
    findById: (id, signal) => run(signal, () => items.get(id)),
    findByNameKey: (key, signal) =>
      run(signal, () => [...items.values()].find((item) => nameKey(item.name) === key)),
    list: (limit, offset, signal) =>
      run(signal, () => {
        const all = [...items.values()];
        return { items: all.slice(offset, offset + limit), total: all.length };
      }),
  };
}
