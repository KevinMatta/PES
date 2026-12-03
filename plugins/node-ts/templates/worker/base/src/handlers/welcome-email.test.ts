import { describe, expect, it } from 'vitest';
import { PermanentError, createRouter } from '../pipeline/pipeline.ts';
import { silentLog } from '../test-support.ts';
import { WELCOME_EMAIL, createWelcomeEmailHandler } from './welcome-email.ts';

const context = { signal: new AbortController().signal, log: silentLog };

describe('welcome email handler', () => {
  it('sends the email for a valid payload', async () => {
    const sent: string[] = [];
    const handler = createWelcomeEmailHandler({
      sendWelcome: (to) => {
        sent.push(to);
        return Promise.resolve();
      },
    });

    await handler(
      {
        id: '1',
        type: WELCOME_EMAIL,
        attempts: 1,
        body: { userId: 'u1', email: 'ada@example.com' },
      },
      context,
    );

    expect(sent).toEqual(['ada@example.com']);
  });

  it('rejects an invalid payload as a permanent error', async () => {
    const handler = createWelcomeEmailHandler({ sendWelcome: () => Promise.resolve() });

    await expect(
      handler({ id: '1', type: WELCOME_EMAIL, attempts: 1, body: { userId: '' } }, context),
    ).rejects.toBeInstanceOf(PermanentError);
  });

  it('the router rejects unknown message types permanently', async () => {
    const router = createRouter({});

    await expect(
      router({ id: '1', type: 'nope', attempts: 1, body: {} }, context),
    ).rejects.toBeInstanceOf(PermanentError);
  });
});
