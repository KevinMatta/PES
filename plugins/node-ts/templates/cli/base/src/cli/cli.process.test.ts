import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { describe, expect, it } from 'vitest';

const execFileAsync = promisify(execFile);

/** End-to-end: runs the real entry point in a child process (Node strips the types). */
async function cli(...args: string[]): Promise<{ code: number; stdout: string; stderr: string }> {
  try {
    const { stdout, stderr } = await execFileAsync(process.execPath, ['src/main.ts', ...args]);
    return { code: 0, stdout, stderr };
  } catch (error) {
    const failure = error as { code: number; stdout: string; stderr: string };
    return { code: failure.code, stdout: failure.stdout, stderr: failure.stderr };
  }
}

describe('CLI process', () => {
  it('exits 0 and writes the greeting to stdout', async () => {
    const result = await cli('greet', 'Ada');

    expect(result).toMatchObject({ code: 0, stdout: 'Hello, Ada!\n' });
  });

  it('exits 2 and writes the diagnostic to stderr on misuse', async () => {
    const result = await cli('greet');

    expect(result.code).toBe(2);
    expect(result.stdout).toBe('');
    expect(result.stderr).toContain('error:');
  });

  it('exits 1 for a missing file', async () => {
    const result = await cli('stats', 'missing.txt');

    expect(result.code).toBe(1);
  });
});
