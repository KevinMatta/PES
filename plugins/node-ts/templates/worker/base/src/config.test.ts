import { describe, expect, it } from 'vitest';
import { loadConfig } from './config.ts';

describe('loadConfig', () => {
  it('applies defaults', () => {
    expect(loadConfig({})).toMatchObject({
      concurrency: 4,
      maxAttempts: 5,
      shutdownTimeoutMs: 25_000,
    });
  });

  it('fails fast on invalid values', () => {
    expect(() => loadConfig({ CONCURRENCY: '0' })).toThrow(
      /Invalid configuration[\s\S]*CONCURRENCY/,
    );
  });
});
