import { describe, expect, it } from 'vitest';
import { createInMemoryQueue } from './in-memory-queue.ts';

describe('in-memory queue', () => {
  it('delivers to a waiting receiver and counts attempts', async () => {
    const queue = createInMemoryQueue();
    const waiting = queue.receive(new AbortController().signal);

    queue.publish({ id: 'a', type: 't', body: 1 });

    expect(await waiting).toMatchObject({ id: 'a', attempts: 1 });
  });

  it('resolves undefined when the receiver is aborted while waiting', async () => {
    const queue = createInMemoryQueue();
    const controller = new AbortController();
    const waiting = queue.receive(controller.signal);

    controller.abort();

    expect(await waiting).toBeUndefined();
  });

  it('redelivers a retried message with a higher attempt count', async () => {
    const queue = createInMemoryQueue();
    const signal = new AbortController().signal;
    queue.publish({ id: 'a', type: 't', body: 1 });
    await queue.receive(signal);

    await queue.retry('a');

    expect(await queue.receive(signal)).toMatchObject({ id: 'a', attempts: 2 });
  });
});
