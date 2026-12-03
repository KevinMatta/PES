import { parseArgs } from 'node:util';
import { commands } from '../commands/index.ts';
import type { Command } from '../commands/command.ts';
import { CommandFailure, ExitCode, UsageError } from './errors.ts';
import { createOutput } from './output.ts';
import type { Output, TextStream } from './output.ts';
import { VERSION } from './version.ts';

export interface Io {
  readonly stdout: TextStream;
  readonly stderr: TextStream;
  readonly signal: AbortSignal;
}

function helpText(): string {
  const lines = commands.map((command) => `  ${command.usage.padEnd(32)} ${command.summary}`);
  return [
    'Usage: <tool> <command> [options]',
    '',
    'Commands:',
    ...lines,
    '',
    'Options:',
    '  -h, --help     Show help',
    '  -v, --version  Show version',
  ].join('\n');
}

function parse(command: Command, args: readonly string[]) {
  try {
    return parseArgs({
      args: [...args],
      options: command.options,
      allowPositionals: true,
      strict: true,
    });
  } catch (error) {
    throw new UsageError(error instanceof Error ? error.message : String(error));
  }
}

async function dispatch(
  argv: readonly string[],
  output: Output,
  signal: AbortSignal,
): Promise<ExitCode> {
  const [name, ...rest] = argv;
  if (name === undefined || name === '-h' || name === '--help') {
    output.out(helpText());
    return name === undefined ? ExitCode.Usage : ExitCode.Ok;
  }
  if (name === '-v' || name === '--version') {
    output.out(VERSION);
    return ExitCode.Ok;
  }
  const command = commands.find((candidate) => candidate.name === name);
  if (command === undefined) {
    throw new UsageError(`Unknown command "${name}".`);
  }
  const { values, positionals } = parse(command, rest);
  return command.run({ values, positionals, output, signal });
}

/** Runs the CLI and returns the exit code; never throws and never exits the process itself. */
export async function run(argv: readonly string[], io: Io): Promise<ExitCode> {
  const output = createOutput(io.stdout, io.stderr);
  try {
    return await dispatch(argv, output, io.signal);
  } catch (error) {
    if (error instanceof UsageError) {
      output.err(`error: ${error.message}\nRun with --help for usage.`);
      return ExitCode.Usage;
    }
    if (error instanceof CommandFailure) {
      output.err(`error: ${error.message}`);
      return ExitCode.Failure;
    }
    if (error instanceof Error && error.name === 'AbortError') {
      return ExitCode.Interrupted;
    }
    output.err('error: unexpected failure.');
    return ExitCode.Failure;
  }
}
