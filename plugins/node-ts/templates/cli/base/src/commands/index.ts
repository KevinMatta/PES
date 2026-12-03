import type { Command } from './command.ts';
import { greet } from './greet.ts';
import { stats } from './stats.ts';

/** Register a new command here (and nowhere else). */
export const commands: readonly Command[] = [greet, stats];
