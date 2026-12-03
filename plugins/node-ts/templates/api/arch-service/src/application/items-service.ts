import { randomUUID } from 'node:crypto';
import { DuplicateItemError, nameKey } from '../domain/item.ts';
import type { Item, NewItem } from '../domain/item.ts';
import type { ItemRepository } from './item-repository.ts';

export interface ItemsService {
  create(input: NewItem, signal?: AbortSignal): Promise<Item>;
  get(id: string, signal?: AbortSignal): Promise<Item | undefined>;
  list(
    limit: number,
    offset: number,
    signal?: AbortSignal,
  ): Promise<{ items: Item[]; total: number }>;
}

export function createItemsService(
  repository: ItemRepository,
  now: () => Date = () => new Date(),
): ItemsService {
  return {
    async create(input, signal) {
      if ((await repository.findByNameKey(nameKey(input.name), signal)) !== undefined) {
        throw new DuplicateItemError(input.name);
      }
      const item: Item = { id: randomUUID(), ...input, createdAt: now() };
      await repository.insert(item, signal);
      return item;
    },
    get: (id, signal) => repository.findById(id, signal),
    list: (limit, offset, signal) => repository.list(limit, offset, signal),
  };
}
