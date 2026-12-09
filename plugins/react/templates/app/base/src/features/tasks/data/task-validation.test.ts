import { describe, expect, it } from 'vitest';

import { validateTitle } from './task-validation';

describe('validateTitle', () => {
  it('requires text', () => {
    expect(validateTitle('   ')).toBe('Title is required.');
  });

  it('limits the length', () => {
    expect(validateTitle('x'.repeat(101))).toMatch(/at most 100/);
  });

  it('accepts a title of exactly the maximum length, ignoring surrounding spaces', () => {
    expect(validateTitle('x'.repeat(100))).toBeNull();
    expect(validateTitle(`  ${'x'.repeat(100)}  `)).toBeNull();
  });

  it.each(['', '\t\n', '\u00a0'])('treats %j as blank', (title) => {
    expect(validateTitle(title)).toBe('Title is required.');
  });

  it('accepts a normal title', () => {
    expect(validateTitle('Buy milk')).toBeNull();
  });
});
