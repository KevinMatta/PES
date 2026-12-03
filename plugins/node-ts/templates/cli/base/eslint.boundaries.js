// Module boundaries (ARCH-001) for the layered-commands architecture, resolved on real file paths:
// main -> cli -> commands -> core. core is pure logic and imports nothing from the shell.
export const boundaryZones = [
  {
    target: './src/core',
    from: ['./src/commands', './src/cli', './src/main.ts'],
    message: 'core is pure logic: it must not import commands, cli or main (ARCH-001).',
  },
  {
    target: './src/commands',
    from: ['./src/cli/run.ts', './src/main.ts'],
    message:
      'commands depend on core and on the cli output/error types only, never on the dispatcher or main (ARCH-001).',
  },
];
