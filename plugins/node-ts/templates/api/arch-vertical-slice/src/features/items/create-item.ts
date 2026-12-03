import { HttpProblem, ProblemSchema } from '../../platform/problem-details.ts';
import type { App } from '../../platform/types.ts';
import { ItemSchema, NewItemSchema } from './item.ts';
import type { ItemsStore } from './items-store.ts';

export function registerCreateItem(app: App, store: ItemsStore): void {
  app.post(
    '/items',
    {
      schema: {
        tags: ['items'],
        summary: 'Create an item',
        body: NewItemSchema,
        response: { 201: ItemSchema, 400: ProblemSchema, 409: ProblemSchema },
      },
    },
    async (request, reply) => {
      const created = await store.add(request.body, request.signal);
      if (created === 'duplicate') {
        throw new HttpProblem(409, `An item named "${request.body.name}" already exists.`);
      }
      return reply.status(201).header('location', `/items/${created.id}`).send(created);
    },
  );
}
