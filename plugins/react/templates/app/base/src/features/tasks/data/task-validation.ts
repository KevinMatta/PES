import { isBlank } from '../../../shared/validators/not-blank';
import { MAX_TITLE_LENGTH } from './task.model';

/** Returns the user-facing error for a task title, or `null` when it is valid. */
export function validateTitle(title: string): string | null {
  if (isBlank(title)) {
    return 'Title is required.';
  }
  if (title.trim().length > MAX_TITLE_LENGTH) {
    return `Title must be at most ${String(MAX_TITLE_LENGTH)} characters.`;
  }
  return null;
}
