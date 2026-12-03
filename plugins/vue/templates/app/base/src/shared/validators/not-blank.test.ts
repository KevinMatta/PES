import { describe, expect, it } from 'vitest';

import { isBlank } from './not-blank';

describe('isBlank', () => {
  it.each(['', '   ', '\t\n'])('treats %j as blank', (value) => {
    expect(isBlank(value)).toBe(true);
  });

  it('accepts text with surrounding whitespace', () => {
    expect(isBlank('  write tests ')).toBe(false);
  });
});
