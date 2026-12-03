import { createItemsService } from './application/items-service.ts';
import { registerItemsRoutes } from './http/items-routes.ts';
import { createInMemoryItemRepository } from './infrastructure/in-memory-item-repository.ts';
import type { App } from './platform/types.ts';

/** Composition root: the only module that wires infrastructure into the application layer. */
export function registerRoutes(app: App): void {
  const service = createItemsService(createInMemoryItemRepository());
  registerItemsRoutes(app, service);
}
