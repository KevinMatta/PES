import { mount } from '@vue/test-utils';
import { describe, expect, it } from 'vitest';

import type { Task } from '../data/task.model';
import TaskList from './TaskList.vue';

const tasks: Task[] = [
  { id: 1, title: 'Write tests', priority: 'high', done: false },
  { id: 2, title: 'Ship it', priority: 'low', done: true },
];

describe('TaskList', () => {
  it('renders a labelled checkbox per task', () => {
    const wrapper = mount(TaskList, { props: { tasks } });

    const boxes = wrapper.findAll<HTMLInputElement>('input[type="checkbox"]');
    expect(boxes).toHaveLength(2);
    expect(boxes[0]?.element.checked).toBe(false);
    expect(boxes[1]?.element.checked).toBe(true);
    expect(wrapper.text()).toContain('Write tests (high)');
  });

  it('emits the new completion state', async () => {
    const wrapper = mount(TaskList, { props: { tasks } });

    await wrapper.findAll('input')[0]?.setValue(true);

    expect(wrapper.emitted('toggle')).toEqual([[1, true]]);
  });
});
