/** A unit of work as delivered by the queue. */
export interface Message {
  readonly id: string;
  readonly type: string;
  /** Untrusted until a handler parses it with its zod schema. */
  readonly body: unknown;
  /** How many times this message has been delivered, including the current delivery (starts at 1). */
  readonly attempts: number;
}

/**
 * Queue port. Adapters (SQS, RabbitMQ, Postgres, ...) implement it; handlers never see the adapter.
 * Delivery is at-least-once, so handlers must be idempotent.
 */
export interface Queue {
  /** Resolves with the next message, or undefined once `signal` aborts (no more intake). */
  receive(signal: AbortSignal): Promise<Message | undefined>;
  ack(id: string): Promise<void>;
  /** Make the message available again. */
  retry(id: string): Promise<void>;
  /** Park the message for inspection; it is never redelivered. */
  deadLetter(id: string, reason: string): Promise<void>;
}
