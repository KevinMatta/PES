import { describe, expect, it } from 'vitest';
import { loadConfig } from './config.ts';

describe('loadConfig', () => {
  it('applies safe defaults', () => {
    const config = loadConfig({});

    expect(config).toMatchObject({
      host: '127.0.0.1',
      port: 3000,
      logLevel: 'info',
      apiTokens: [],
    });
  });

  it('splits and trims API_TOKENS', () => {
    expect(loadConfig({ API_TOKENS: ' a, b ,,c' }).apiTokens).toEqual(['a', 'b', 'c']);
  });

  it('fails fast with a readable message on invalid values', () => {
    expect(() => loadConfig({ PORT: 'abc' })).toThrow(/Invalid configuration[\s\S]*PORT/);
  });
});
