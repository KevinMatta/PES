#!/usr/bin/env node
import { run } from './cli/run.ts';

// Composition root: the only module that touches process streams, signals and the exit code.
const controller = new AbortController();
process.once('SIGINT', () => {
  controller.abort();
});

process.exitCode = await run(process.argv.slice(2), {
  stdout: process.stdout,
  stderr: process.stderr,
  signal: controller.signal,
});
