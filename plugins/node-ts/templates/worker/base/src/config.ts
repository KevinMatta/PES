import { z } from 'zod';

const EnvSchema = z.object({
  LOG_LEVEL: z.enum(['fatal', 'error', 'warn', 'info', 'debug', 'trace', 'silent']).default('info'),
  CONCURRENCY: z.coerce.number().int().min(1).max(256).default(4),
  MAX_ATTEMPTS: z.coerce.number().int().min(1).max(100).default(5),
  SHUTDOWN_TIMEOUT_MS: z.coerce.number().int().positive().default(25_000),
  HEALTH_PORT: z.coerce.number().int().min(0).max(65535).default(8081),
});

export interface WorkerConfig {
  readonly logLevel: 'fatal' | 'error' | 'warn' | 'info' | 'debug' | 'trace' | 'silent';
  readonly concurrency: number;
  readonly maxAttempts: number;
  /** Time in-flight handlers get to finish after SIGTERM before they are cancelled. */
  readonly shutdownTimeoutMs: number;
  readonly healthPort: number;
}

/** Parses and validates the environment once, at startup; throws with a readable message. */
export function loadConfig(env: Readonly<Record<string, string | undefined>>): WorkerConfig {
  const parsed = EnvSchema.safeParse(env);
  if (!parsed.success) {
    throw new Error(`Invalid configuration: ${z.prettifyError(parsed.error)}`);
  }
  const values = parsed.data;
  return {
    logLevel: values.LOG_LEVEL,
    concurrency: values.CONCURRENCY,
    maxAttempts: values.MAX_ATTEMPTS,
    shutdownTimeoutMs: values.SHUTDOWN_TIMEOUT_MS,
    healthPort: values.HEALTH_PORT,
  };
}
