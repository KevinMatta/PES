import { z } from 'zod';
import type { ItemsService } from '../application/items-service.ts';
import { DuplicateItemError } from '../domain/item.ts';
import type { Item } from '../domain/item.ts';
import { HttpProblem, ProblemSchema } from '../platform/problem-details.ts';
import type { App } from '../platform/types.ts';

const ItemDto = z.object({
  id: z.uuid(),
  name: z.string(),
  quantity: z.number().int().nonnegative(),
  createdAt: z.iso.datetime(),
});
const NewItemDto = z.object({
  name: z.string().trim().min(1).max(80),
  quantity: z.number().int().nonnegative().max(1_000_000),
});

/** Domain entities never leave the service as-is (API-001): map to the transport DTO. */
function toDto(item: Item): z.infer<typeof ItemDto> {
  return {
    id: item.id,
    name: item.name,
    quantity: item.quantity,
    createdAt: item.createdAt.toISOString(),
  };
}

/** Handlers only translate HTTP to use-case calls and back (ARCH-002). */
export function registerItemsRoutes(app: App, service: ItemsService): void {
  registerCreate(app, service);
  registerGet(app, service);
  registerList(app, service);
}

function registerCreate(app: App, service: ItemsService): void {
  app.post(
    '/items',
    {
      schema: {
        tags: ['items'],
        summary: 'Create an item',
        body: NewItemDto,
        response: { 201: ItemDto, 400: ProblemSchema, 409: ProblemSchema },
      },
    },
    async (request, reply) => {
      try {
        const item = await service.create(request.body, request.signal);
        return await reply.status(201).header('location', `/items/${item.id}`).send(toDto(item));
      } catch (error) {
        if (error instanceof DuplicateItemError) {
          throw new HttpProblem(409, error.message);
        }
        throw error;
      }
    },
  );
}

function registerGet(app: App, service: ItemsService): void {
  app.get(
    '/items/:id',
    {
      schema: {
        tags: ['items'],
        summary: 'Get an item by id',
        params: z.object({ id: z.uuid() }),
        response: { 200: ItemDto, 404: ProblemSchema },
      },
    },
    async (request) => {
      const item = await service.get(request.params.id, request.signal);
      if (item === undefined) {
        throw new HttpProblem(404, `Item ${request.params.id} was not found.`);
      }
      return toDto(item);
    },
  );
}

function registerList(app: App, service: ItemsService): void {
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
            items: z.array(ItemDto),
            total: z.number().int(),
            limit: z.number().int(),
            offset: z.number().int(),
          }),
        },
      },
    },
    async (request) => {
      const { limit, offset } = request.query;
      const page = await service.list(limit, offset, request.signal);
      return { items: page.items.map(toDto), total: page.total, limit, offset };
    },
  );
}
