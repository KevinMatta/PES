import type { Logger } from './logger.ts';
import { PermanentError } from './pipeline/pipeline.ts';
import type { Handler } from './pipeline/pipeline.ts';
import type { Message, Queue } from './queue/queue.ts';

export interface WorkerOptions {
  readonly queue: Queue;
  readonly handler: Handler;
  readonly concurrency: number;
  readonly maxAttempts: number;
  readonly log: Logger;
  /** Aborts to stop taking new messages (SIGTERM). In-flight handlers keep running. */
  readonly stop: AbortSignal;
  /** Aborts to cancel in-flight handlers once the grace period is over. */
  readonly cancel: AbortSignal;
}

async function settle(message: Message, error: unknown, options: WorkerOptions): Promise<void> {
  const { queue, maxAttempts, log } = options;
  const reason = error instanceof Error ? error.message : 'unknown error';
  if (error instanceof PermanentError || message.attempts >= maxAttempts) {
    log.error({ messageId: message.id, reason }, 'message dead-lettered');
    await queue.deadLetter(message.id, reason);
    return;
  }
  await queue.retry(message.id);
}

async function handleOne(message: Message, options: WorkerOptions): Promise<void> {
  try {
    await options.handler(message, { signal: options.cancel, log: options.log });
  } catch (error) {
    await settle(message, error, options);
    return;
  }
  await options.queue.ack(message.id);
}

async function consume(options: WorkerOptions): Promise<void> {
  while (!options.stop.aborted) {
    const message = await options.queue.receive(options.stop);
    if (message === undefined) {
      return;
    }
    await handleOne(message, options);
  }
}

/**
 * Runs `concurrency` consumers. Resolves after `stop` aborts and every in-flight message has been
 * acknowledged, retried or dead-lettered, so no accepted work is dropped on shutdown.
 */
export async function runWorker(options: WorkerOptions): Promise<void> {
  await Promise.all(Array.from({ length: options.concurrency }, () => consume(options)));
}
