import { describe, expect, it } from 'vitest';

import { validateTitle } from './task-validation';

describe('validateTitle', () => {
  it('requires text', () => {
    expect(validateTitle('   ')).toBe('Title is required.');
  });

  it('limits the length', () => {
    expect(validateTitle('x'.repeat(101))).toMatch(/at most 100/);
  });

  it('accepts a normal title', () => {
    expect(validateTitle('Buy milk')).toBeNull();
  });
});
