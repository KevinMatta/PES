import { describe, expect, it } from 'vitest';
import { createInMemoryIdempotencyStore, withIdempotency } from './pipeline/idempotency.ts';
import { PermanentError, compose } from './pipeline/pipeline.ts';
import type { Handler } from './pipeline/pipeline.ts';
import { createInMemoryQueue } from './queue/in-memory-queue.ts';
import { deferred, flush, silentLog } from './test-support.ts';
import { runWorker } from './worker.ts';

function start(handler: Handler, maxAttempts = 3) {
  const queue = createInMemoryQueue();
  const stop = new AbortController();
  const cancel = new AbortController();
  const done = runWorker({
    queue,
    handler,
    concurrency: 2,
    maxAttempts,
    log: silentLog,
    stop: stop.signal,
    cancel: cancel.signal,
  });
  return { queue, stop, cancel, done };
}

describe('worker', () => {
  it('acknowledges handled messages', async () => {
    const seen: string[] = [];
    const { queue, stop, done } = start((message) => {
      seen.push(message.id);
      return Promise.resolve();
    });

    queue.publish({ id: 'a', type: 't', body: {} });
    await flush();
    stop.abort();
    await done;

    expect(seen).toEqual(['a']);
    expect(queue.deadLetters).toEqual([]);
  });

  it('retries a failing message and succeeds on a later attempt', async () => {
    const attempts: number[] = [];
    const { queue, stop, done } = start((message) => {
      attempts.push(message.attempts);
      return message.attempts < 3 ? Promise.reject(new Error('flaky')) : Promise.resolve();
    });

    queue.publish({ id: 'a', type: 't', body: {} });
    await flush();
    stop.abort();
    await done;

    expect(attempts).toEqual([1, 2, 3]);
    expect(queue.deadLetters).toEqual([]);
  });

  it('dead-letters after the maximum number of attempts', async () => {
    const { queue, stop, done } = start(() => Promise.reject(new Error('always')), 2);

    queue.publish({ id: 'a', type: 't', body: {} });
    await flush();
    stop.abort();
    await done;

    expect(queue.deadLetters).toHaveLength(1);
    expect(queue.deadLetters[0]).toMatchObject({ reason: 'always', message: { attempts: 2 } });
  });

  it('dead-letters a permanent error immediately', async () => {
    const { queue, stop, done } = start(() => Promise.reject(new PermanentError('bad payload')));

    queue.publish({ id: 'a', type: 't', body: {} });
    await flush();
    stop.abort();
    await done;

    expect(queue.deadLetters[0]?.message.attempts).toBe(1);
  });

  it('processes a redelivered message only once with the idempotency middleware', async () => {
    let calls = 0;
    const handler = compose(() => {
      calls += 1;
      return Promise.resolve();
    }, withIdempotency(createInMemoryIdempotencyStore()));
    const { queue, stop, done } = start(handler);

    queue.publish({ id: 'same', type: 't', body: {} });
    queue.publish({ id: 'same', type: 't', body: {} });
    await flush();
    stop.abort();
    await done;

    expect(calls).toBe(1);
  });

  it('lets a failed message run again because the idempotency claim is released', async () => {
    let calls = 0;
    const handler = compose(() => {
      calls += 1;
      return calls === 1 ? Promise.reject(new Error('once')) : Promise.resolve();
    }, withIdempotency(createInMemoryIdempotencyStore()));
    const { queue, stop, done } = start(handler);

    queue.publish({ id: 'a', type: 't', body: {} });
    await flush();
    stop.abort();
    await done;

    expect(calls).toBe(2);
  });
});

describe('graceful shutdown', () => {
  it('stops taking messages but finishes the in-flight one before resolving', async () => {
    const gate = deferred();
    const started: string[] = [];
    const finished: string[] = [];
    const { queue, stop, done } = start(async (message) => {
      started.push(message.id);
      await gate.promise;
      finished.push(message.id);
    });
    queue.publish({ id: 'in-flight', type: 't', body: {} });
    await flush();

    stop.abort();
    queue.publish({ id: 'too-late', type: 't', body: {} });
    let resolved = false;
    void done.then(() => {
      resolved = true;
    });
    await flush();

    expect(resolved).toBe(false);
    gate.resolve();
    await done;
    expect(started).toEqual(['in-flight']);
    expect(finished).toEqual(['in-flight']);
    expect(queue.pendingCount()).toBe(1);
  });

  it('cancels in-flight handlers through their signal when the grace period is over', async () => {
    const { queue, stop, cancel, done } = start(
      (_message, { signal }) =>
        new Promise<void>((_resolve, reject) => {
          signal.addEventListener('abort', () => {
            reject(new Error('cancelled'));
          });
        }),
    );
    queue.publish({ id: 'slow', type: 't', body: {} });
    await flush();

    stop.abort();
    cancel.abort();
    await done;

    expect(queue.pendingCount()).toBe(1); // retried, not lost
  });
});
