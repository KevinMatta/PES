import type { Middleware } from './pipeline.ts';

export type ClaimResult = 'started' | 'done' | 'in-progress';

/** Remembers which message ids were processed. Use a durable store (database, Redis) in production. */
export interface IdempotencyStore {
  begin(key: string): Promise<ClaimResult>;
  complete(key: string): Promise<void>;
  /** Called after a failure so a retry can run again. */
  abandon(key: string): Promise<void>;
}

export function createInMemoryIdempotencyStore(): IdempotencyStore {
  const state = new Map<string, 'done' | 'in-progress'>();
  return {
    begin: (key) => {
      const current = state.get(key);
      if (current !== undefined) {
        return Promise.resolve(current);
      }
      state.set(key, 'in-progress');
      return Promise.resolve('started');
    },
    complete: (key) => {
      state.set(key, 'done');
      return Promise.resolve();
    },
    abandon: (key) => {
      state.delete(key);
      return Promise.resolve();
    },
  };
}

/** Duplicate deliveries of an already processed (or running) message id are acknowledged and skipped. */
export function withIdempotency(store: IdempotencyStore): Middleware {
  return (next) => async (message, context) => {
    if ((await store.begin(message.id)) !== 'started') {
      context.log.info({ messageId: message.id }, 'duplicate delivery skipped');
      return;
    }
    try {
      await next(message, context);
    } catch (error) {
      await store.abandon(message.id);
      throw error;
    }
    await store.complete(message.id);
  };
}
