import { describe, expect, it, vi } from 'vitest';

import { render } from '../../../../test/render';
import type { Task } from '../data/task.model';
import TaskList from './TaskList.svelte';

const tasks: Task[] = [
  { id: 1, title: 'Write tests', priority: 'high', done: false },
  { id: 2, title: 'Ship it', priority: 'low', done: true },
];

describe('TaskList', () => {
  it('renders a labelled checkbox per task', () => {
    const container = render(TaskList, { tasks, ontoggle: vi.fn() });

    const boxes = container.querySelectorAll<HTMLInputElement>('input[type="checkbox"]');
    expect(boxes).toHaveLength(2);
    expect(boxes[0]?.checked).toBe(false);
    expect(boxes[1]?.checked).toBe(true);
    expect(container.textContent).toContain('Write tests (high)');
  });

  it('reports the new completion state', () => {
    const ontoggle = vi.fn();
    const container = render(TaskList, { tasks, ontoggle });

    container.querySelector<HTMLInputElement>('input')?.click();

    expect(ontoggle).toHaveBeenCalledWith(1, true);
  });
});
