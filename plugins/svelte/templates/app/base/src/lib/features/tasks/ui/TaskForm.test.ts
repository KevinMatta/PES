import { describe, expect, it, vi } from 'vitest';

import { render, tick, type } from '../../../../test/render';
import TaskForm from './TaskForm.svelte';

async function submitWith(save: () => Promise<boolean>, title: string, priority?: string) {
  const container = render(TaskForm, { save });
  const input = container.querySelector('input')!;
  await type(input, title);
  if (priority !== undefined) {
    const select = container.querySelector('select')!;
    select.value = priority;
    select.dispatchEvent(new Event('change', { bubbles: true }));
  }
  container.querySelector('form')!.dispatchEvent(new SubmitEvent('submit', { cancelable: true }));
  await vi.waitFor(() => {
    expect(container.querySelector('[role="alert"]')).not.toBeNull();
  });
  await tick();
  return { container, input };
}

describe('TaskForm', () => {
  it('shows an accessible error and does not save a blank title', async () => {
    const save = vi.fn().mockResolvedValue(true);

    const { container, input } = await submitWith(save, '   ');

    expect(container.querySelector('[role="alert"]')?.textContent).toBe('Title is required.');
    expect(input.getAttribute('aria-invalid')).toBe('true');
    expect(save).not.toHaveBeenCalled();
  });

  it('saves the trimmed title with the chosen priority and clears the field', async () => {
    const save = vi.fn().mockResolvedValue(true);

    const { input } = await submitWith(save, '  Buy milk ', 'high');
    await vi.waitFor(() => {
      expect(input.value).toBe('');
    });

    expect(save).toHaveBeenCalledWith({ title: 'Buy milk', priority: 'high' });
  });

  it('keeps the input when saving failed', async () => {
    const save = vi.fn().mockResolvedValue(false);

    const { input } = await submitWith(save, 'Buy milk');

    expect(save).toHaveBeenCalledTimes(1);
    expect(input.value).toBe('Buy milk');
  });
});
