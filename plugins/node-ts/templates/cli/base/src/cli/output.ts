/** Minimal writable surface, satisfied by process.stdout/stderr and by test doubles. */
export interface TextStream {
  write(text: string): unknown;
}

/** All user-visible output goes through here: results to stdout, diagnostics to stderr. */
export interface Output {
  out(line: string): void;
  err(line: string): void;
}

export function createOutput(stdout: TextStream, stderr: TextStream): Output {
  return {
    out: (line) => {
      stdout.write(`${line}\n`);
    },
    err: (line) => {
      stderr.write(`${line}\n`);
    },
  };
}
