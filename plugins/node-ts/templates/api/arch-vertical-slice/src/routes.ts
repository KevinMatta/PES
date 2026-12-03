import { registerItemsFeature } from './features/items/index.ts';
import type { App } from './platform/types.ts';

/** Composition root for features: add one line per vertical slice. */
export function registerRoutes(app: App): void {
  registerItemsFeature(app);
}
