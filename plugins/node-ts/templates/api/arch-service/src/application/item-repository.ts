import type { Item } from '../domain/item.ts';

/** Port implemented by the infrastructure layer (dependency inversion). */
export interface ItemRepository {
  insert(item: Item, signal?: AbortSignal): Promise<void>;
  findById(id: string, signal?: AbortSignal): Promise<Item | undefined>;
  findByNameKey(key: string, signal?: AbortSignal): Promise<Item | undefined>;
  list(
    limit: number,
    offset: number,
    signal?: AbortSignal,
  ): Promise<{ items: Item[]; total: number }>;
}
