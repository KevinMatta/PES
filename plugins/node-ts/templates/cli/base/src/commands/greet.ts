import { ExitCode, UsageError } from '../cli/errors.ts';
import { greeting } from '../core/greeting.ts';
import type { Command } from './command.ts';

export const greet: Command = {
  name: 'greet',
  summary: 'Print a greeting',
  usage: 'greet <name> [--shout] [--json]',
  options: {
    shout: { type: 'boolean' },
    json: { type: 'boolean' },
  },
  run({ values, positionals, output }) {
    const [name, ...extra] = positionals;
    if (name === undefined || extra.length > 0) {
      throw new UsageError('greet takes exactly one <name>.');
    }
    const message = greeting(name, values['shout'] === true);
    output.out(values['json'] === true ? JSON.stringify({ message }) : message);
    return Promise.resolve(ExitCode.Ok);
  },
};
