import { readFile } from 'node:fs/promises';
import { CommandFailure, ExitCode, UsageError } from '../cli/errors.ts';
import { countText } from '../core/text-stats.ts';
import type { Command } from './command.ts';

export const stats: Command = {
  name: 'stats',
  summary: 'Count lines, words and bytes of a file',
  usage: 'stats <file> [--json]',
  options: { json: { type: 'boolean' } },
  async run({ values, positionals, output, signal }) {
    const [file, ...extra] = positionals;
    if (file === undefined || extra.length > 0) {
      throw new UsageError('stats takes exactly one <file>.');
    }
    let text: string;
    try {
      text = await readFile(file, { encoding: 'utf8', signal });
    } catch (error) {
      if (error instanceof Error && error.name === 'AbortError') {
        throw error;
      }
      throw new CommandFailure(
        `Cannot read "${file}": ${(error as NodeJS.ErrnoException).code ?? 'unknown error'}.`,
      );
    }
    const result = countText(text);
    output.out(
      values['json'] === true
        ? JSON.stringify(result)
        : `${String(result.lines)} lines, ${String(result.words)} words, ${String(result.bytes)} bytes`,
    );
    return ExitCode.Ok;
  },
};
