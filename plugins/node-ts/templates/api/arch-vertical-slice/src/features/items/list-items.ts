import { z } from 'zod';
import type { App } from '../../platform/types.ts';
import { ItemSchema } from './item.ts';
import type { ItemsStore } from './items-store.ts';

export function registerListItems(app: App, store: ItemsStore): void {
  app.get(
    '/items',
    {
      schema: {
        tags: ['items'],
        summary: 'List items (paginated)',
        querystring: z.object({
          limit: z.coerce.number().int().min(1).max(100).default(20),
          offset: z.coerce.number().int().min(0).default(0),
        }),
        response: {
          200: z.object({
            items: z.array(ItemSchema),
            total: z.number().int(),
            limit: z.number().int(),
            offset: z.number().int(),
          }),
        },
      },
    },
    async (request) => {
      const { limit, offset } = request.query;
      const page = await store.list(limit, offset, request.signal);
      return { items: [...page.items], total: page.total, limit, offset };
    },
  );
}
