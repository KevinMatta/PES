import { z } from 'zod';
import { HttpProblem, ProblemSchema } from '../../platform/problem-details.ts';
import type { App } from '../../platform/types.ts';
import { ItemSchema } from './item.ts';
import type { ItemsStore } from './items-store.ts';

export function registerGetItem(app: App, store: ItemsStore): void {
  app.get(
    '/items/:id',
    {
      schema: {
        tags: ['items'],
        summary: 'Get an item by id',
        params: z.object({ id: z.uuid() }),
        response: { 200: ItemSchema, 404: ProblemSchema },
      },
    },
    async (request) => {
      const item = await store.find(request.params.id, request.signal);
      if (item === undefined) {
        throw new HttpProblem(404, `Item ${request.params.id} was not found.`);
      }
      return item;
    },
  );
}
