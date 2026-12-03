import { describe, expect, it } from 'vitest';
import { greeting } from './greeting.ts';
import { countText } from './text-stats.ts';

describe('greeting', () => {
  it('trims the name and can shout', () => {
    expect(greeting('  Ada ', false)).toBe('Hello, Ada!');
    expect(greeting('Ada', true)).toBe('HELLO, ADA!');
  });
});

describe('countText', () => {
  it('counts lines, words and bytes', () => {
    expect(countText('one two\nthree\n')).toEqual({ lines: 2, words: 3, bytes: 14 });
  });

  it('handles empty text and multibyte characters', () => {
    expect(countText('')).toEqual({ lines: 0, words: 0, bytes: 0 });
    expect(countText('é').bytes).toBe(2);
  });
});
