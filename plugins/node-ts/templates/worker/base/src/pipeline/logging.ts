import type { Middleware } from './pipeline.ts';

/** Logs every attempt with correlation fields (message id, type, attempt). */
export const withLogging: Middleware = (next) => async (message, context) => {
  const log = context.log.child({
    messageId: message.id,
    type: message.type,
    attempt: message.attempts,
  });
  log.info('handling message');
  try {
    await next(message, { ...context, log });
    log.info('message handled');
  } catch (error) {
    log.warn({ err: error }, 'handler failed');
    throw error;
  }
};
