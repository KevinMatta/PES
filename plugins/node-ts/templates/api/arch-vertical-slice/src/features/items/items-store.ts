import { randomUUID } from 'node:crypto';
import type { Item, NewItem } from './item.ts';

export interface ItemsPage {
  readonly items: readonly Item[];
  readonly total: number;
}

/** Storage for the items slice. Replace the in-memory implementation with a database adapter. */
export interface ItemsStore {
  add(input: NewItem, signal?: AbortSignal): Promise<Item | 'duplicate'>;
  find(id: string, signal?: AbortSignal): Promise<Item | undefined>;
  list(limit: number, offset: number, signal?: AbortSignal): Promise<ItemsPage>;
}

/** Runs `compute` unless the caller already cancelled; a rejected promise otherwise (PERF-010). */
function run<T>(signal: AbortSignal | undefined, compute: () => T): Promise<T> {
  return new Promise<T>((resolve) => {
    signal?.throwIfAborted();
    resolve(compute());
  });
}

export function createInMemoryItemsStore(now: () => Date = () => new Date()): ItemsStore {
  const items = new Map<string, Item>();
  return {
    add: (input, signal) =>
      run(signal, () => {
        const wanted = input.name.toLowerCase();
        if ([...items.values()].some((item) => item.name.toLowerCase() === wanted)) {
          return 'duplicate';
        }
        const item: Item = { id: randomUUID(), ...input, createdAt: now().toISOString() };
        items.set(item.id, item);
        return item;
      }),
    find: (id, signal) => run(signal, () => items.get(id)),
    list: (limit, offset, signal) =>
      run(signal, () => {
        const all = [...items.values()];
        return { items: all.slice(offset, offset + limit), total: all.length };
      }),
  };
}
