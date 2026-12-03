import { z } from 'zod';

export const ItemSchema = z.object({
  id: z.uuid(),
  name: z.string(),
  quantity: z.number().int().nonnegative(),
  createdAt: z.iso.datetime(),
});
export type Item = z.infer<typeof ItemSchema>;

export const NewItemSchema = z.object({
  name: z.string().trim().min(1).max(80),
  quantity: z.number().int().nonnegative().max(1_000_000),
});
export type NewItem = z.infer<typeof NewItemSchema>;
