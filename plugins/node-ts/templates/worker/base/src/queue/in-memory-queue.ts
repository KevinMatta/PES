import type { Message, Queue } from './queue.ts';

export interface NewMessage {
  readonly id: string;
  readonly type: string;
  readonly body: unknown;
}

interface Waiter {
  deliver(message: Message): void;
}

export interface InMemoryQueue extends Queue {
  publish(message: NewMessage): void;
  readonly deadLetters: readonly { readonly message: Message; readonly reason: string }[];
  pendingCount(): number;
}

/** Parks a receiver until a message is published or `signal` aborts (then resolves undefined). */
function waitForMessage(
  waiters: Waiter[],
  signal: AbortSignal,
  take: (message: Message) => Message,
): Promise<Message | undefined> {
  return new Promise<Message | undefined>((resolve) => {
    const waiter: Waiter = {
      deliver: (message) => {
        signal.removeEventListener('abort', onAbort);
        resolve(take(message));
      },
    };
    const onAbort = (): void => {
      waiters.splice(waiters.indexOf(waiter), 1);
      resolve(undefined);
    };
    signal.addEventListener('abort', onAbort, { once: true });
    waiters.push(waiter);
  });
}

/** For tests and local runs. Replace with a durable adapter in production. */
export function createInMemoryQueue(): InMemoryQueue {
  const pending: Message[] = [];
  const waiters: Waiter[] = [];
  const inFlight = new Map<string, Message>();
  const deadLetters: { message: Message; reason: string }[] = [];

  function enqueue(message: Message): void {
    const waiter = waiters.shift();
    if (waiter === undefined) {
      pending.push(message);
      return;
    }
    waiter.deliver(message);
  }

  function take(message: Message): Message {
    const delivered = { ...message, attempts: message.attempts + 1 };
    inFlight.set(delivered.id, delivered);
    return delivered;
  }

  function release(id: string): Message | undefined {
    const message = inFlight.get(id);
    inFlight.delete(id);
    return message;
  }

  return {
    deadLetters,
    pendingCount: () => pending.length,
    publish: (message) => {
      enqueue({ ...message, attempts: 0 });
    },
    receive: (signal) => {
      const next = pending.shift();
      if (next !== undefined) {
        return Promise.resolve(take(next));
      }
      if (signal.aborted) {
        return Promise.resolve(undefined);
      }
      return waitForMessage(waiters, signal, take);
    },
    ack: (id) => {
      release(id);
      return Promise.resolve();
    },
    retry: (id) => {
      const message = release(id);
      if (message !== undefined) {
        enqueue(message);
      }
      return Promise.resolve();
    },
    deadLetter: (id, reason) => {
      const message = release(id);
      if (message !== undefined) {
        deadLetters.push({ message, reason });
      }
      return Promise.resolve();
    },
  };
}
