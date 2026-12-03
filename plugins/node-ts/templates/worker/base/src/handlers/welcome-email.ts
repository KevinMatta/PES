import { z } from 'zod';
import { PermanentError } from '../pipeline/pipeline.ts';
import type { Handler } from '../pipeline/pipeline.ts';

/** Port to the outside world; swap the implementation without touching the handler. */
export interface Notifier {
  sendWelcome(to: string, signal: AbortSignal): Promise<void>;
}

const PayloadSchema = z.object({ userId: z.string().min(1), email: z.email() });

export const WELCOME_EMAIL = 'welcome-email';

/** Validates the untrusted payload (SEC-002), then does the work through the Notifier port. */
export function createWelcomeEmailHandler(notifier: Notifier): Handler {
  return async (message, { signal, log }) => {
    const payload = PayloadSchema.safeParse(message.body);
    if (!payload.success) {
      throw new PermanentError(
        `Invalid ${WELCOME_EMAIL} payload: ${z.prettifyError(payload.error)}`,
      );
    }
    await notifier.sendWelcome(payload.data.email, signal);
    log.info({ userId: payload.data.userId }, 'welcome email sent');
  };
}
