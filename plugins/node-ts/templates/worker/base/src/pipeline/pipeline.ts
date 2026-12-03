import type { Logger } from '../logger.ts';
import type { Message } from '../queue/queue.ts';

export interface HandlerContext {
  /** Aborts when the shutdown grace period is over: stop work and release resources. */
  readonly signal: AbortSignal;
  readonly log: Logger;
}

export type Handler = (message: Message, context: HandlerContext) => Promise<void>;
export type Middleware = (next: Handler) => Handler;

/** Failure that retrying cannot fix (invalid payload, unknown type): dead-lettered immediately. */
export class PermanentError extends Error {
  constructor(message: string, options?: ErrorOptions) {
    super(message, options);
    this.name = 'PermanentError';
  }
}

/** Wraps `handler` so the first middleware is the outermost. */
export function compose(handler: Handler, ...middlewares: readonly Middleware[]): Handler {
  return middlewares.reduceRight<Handler>((next, middleware) => middleware(next), handler);
}

/** Dispatches on `message.type`; unknown types are permanent failures. */
export function createRouter(routes: Readonly<Record<string, Handler>>): Handler {
  return (message, context) => {
    const route = routes[message.type];
    if (route === undefined) {
      return Promise.reject(new PermanentError(`No handler for message type "${message.type}".`));
    }
    return route(message, context);
  };
}
