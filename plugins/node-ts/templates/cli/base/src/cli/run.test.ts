import { describe, expect, it } from 'vitest';
import { run } from './run.ts';

function capture() {
  const out: string[] = [];
  const err: string[] = [];
  return {
    out,
    err,
    io: {
      stdout: { write: (text: string) => out.push(text) },
      stderr: { write: (text: string) => err.push(text) },
      signal: new AbortController().signal,
    },
  };
}

describe('run', () => {
  it('prints a greeting and exits 0', async () => {
    const { io, out } = capture();

    const code = await run(['greet', 'Ada', '--shout'], io);

    expect(code).toBe(0);
    expect(out.join('')).toBe('HELLO, ADA!\n');
  });

  it('prints JSON when asked', async () => {
    const { io, out } = capture();

    await run(['greet', 'Ada', '--json'], io);

    expect(JSON.parse(out.join(''))).toEqual({ message: 'Hello, Ada!' });
  });

  it('exits 2 with a hint on an unknown command', async () => {
    const { io, err, out } = capture();

    const code = await run(['frobnicate'], io);

    expect(code).toBe(2);
    expect(err.join('')).toContain('Unknown command "frobnicate"');
    expect(out).toEqual([]);
  });

  it('exits 2 on an unknown option and on a missing argument', async () => {
    const unknownOption = await run(['greet', 'Ada', '--nope'], capture().io);
    const missing = await run(['greet'], capture().io);

    expect([unknownOption, missing]).toEqual([2, 2]);
  });

  it('exits 1 when the file cannot be read', async () => {
    const { io, err } = capture();

    const code = await run(['stats', 'does-not-exist.txt'], io);

    expect(code).toBe(1);
    expect(err.join('')).toContain('ENOENT');
  });

  it('shows help (exit 0) and requires a command (exit 2)', async () => {
    const help = capture();

    expect(await run(['--help'], help.io)).toBe(0);
    expect(help.out.join('')).toContain('Commands:');
    expect(await run([], capture().io)).toBe(2);
  });

  it('exits 130 when cancelled', async () => {
    const controller = new AbortController();
    controller.abort();
    const { io } = capture();

    const code = await run(['stats', 'package.json'], { ...io, signal: controller.signal });

    expect(code).toBe(130);
  });
});
