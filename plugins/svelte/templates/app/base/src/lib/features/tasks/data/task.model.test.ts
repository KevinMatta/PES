import { describe, expect, it } from 'vitest';

import { parseTask, parseTaskList } from './task.model';

const valid = { id: 1, title: 'Write tests', priority: 'high', done: false };

describe('parseTask', () => {
  it('accepts a well formed task', () => {
    expect(parseTask(valid)).toEqual(valid);
  });

  it.each([null, 'text', { ...valid, id: '1' }, { ...valid, priority: 'urgent' }, { id: 1 }])(
    'rejects %j',
    (payload) => {
      expect(() => parseTask(payload)).toThrow(TypeError);
    },
  );
});

describe('parseTaskList', () => {
  it('maps every item and rejects non arrays', () => {
    expect(parseTaskList([valid])).toEqual([valid]);
    expect(() => parseTaskList({})).toThrow(TypeError);
  });
});
