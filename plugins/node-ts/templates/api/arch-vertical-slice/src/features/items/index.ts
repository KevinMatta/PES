import type { App } from '../../platform/types.ts';
import { registerCreateItem } from './create-item.ts';
import { registerGetItem } from './get-item.ts';
import { registerListItems } from './list-items.ts';
import { createInMemoryItemsStore } from './items-store.ts';
import type { ItemsStore } from './items-store.ts';

/** Wires the items slice. Each use case lives in its own file next to its schema. */
export function registerItemsFeature(
  app: App,
  store: ItemsStore = createInMemoryItemsStore(),
): void {
  registerCreateItem(app, store);
  registerGetItem(app, store);
  registerListItems(app, store);
}
