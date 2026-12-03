import { loadConfig } from './config.ts';
import { createHealthServer } from './health.ts';
import type { HealthState } from './health.ts';
import { WELCOME_EMAIL, createWelcomeEmailHandler } from './handlers/welcome-email.ts';
import { createLogger } from './logger.ts';
import { createInMemoryIdempotencyStore, withIdempotency } from './pipeline/idempotency.ts';
import { withLogging } from './pipeline/logging.ts';
import { compose, createRouter } from './pipeline/pipeline.ts';
import { createInMemoryQueue } from './queue/in-memory-queue.ts';
import { runWorker } from './worker.ts';

// Composition root: reads the environment, wires adapters, owns signals and the exit code.
const config = loadConfig(process.env);
const log = createLogger(config.logLevel);
const queue = createInMemoryQueue(); // replace with a durable adapter that implements Queue
const health: HealthState = { draining: false };
const stop = new AbortController();
const cancel = new AbortController();

const notifier = {
  sendWelcome: () => {
    log.info('would send a welcome email');
    return Promise.resolve();
  },
};
const handler = compose(
  createRouter({ [WELCOME_EMAIL]: createWelcomeEmailHandler(notifier) }),
  withLogging,
  withIdempotency(createInMemoryIdempotencyStore()),
);

const healthServer = createHealthServer(health).listen(config.healthPort);

function shutdown(signal: NodeJS.Signals): void {
  if (stop.signal.aborted) {
    return;
  }
  log.info({ signal }, 'shutting down: draining in-flight messages');
  health.draining = true;
  stop.abort();
  setTimeout(() => {
    log.warn('grace period over: cancelling in-flight handlers');
    cancel.abort();
  }, config.shutdownTimeoutMs).unref();
}
process.once('SIGTERM', () => {
  shutdown('SIGTERM');
});
process.once('SIGINT', () => {
  shutdown('SIGINT');
});

log.info({ concurrency: config.concurrency }, 'worker started');
await runWorker({
  queue,
  handler,
  concurrency: config.concurrency,
  maxAttempts: config.maxAttempts,
  log,
  stop: stop.signal,
  cancel: cancel.signal,
});
healthServer.close();
log.info('worker stopped');
