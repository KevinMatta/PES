import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';

import TaskForm from './TaskForm.vue';

async function submitWith(save: () => Promise<boolean>, title: string, priority?: string) {
  const wrapper = mount(TaskForm, { props: { save } });
  await wrapper.get('input').setValue(title);
  if (priority !== undefined) {
    await wrapper.get('select').setValue(priority);
  }
  await wrapper.get('form').trigger('submit');
  await flushPromises();
  return wrapper;
}

describe('TaskForm', () => {
  it('shows an accessible error and does not save a blank title', async () => {
    const save = vi.fn().mockResolvedValue(true);

    const wrapper = await submitWith(save, '   ');

    expect(wrapper.get('[role="alert"]').text()).toBe('Title is required.');
    expect(wrapper.get('input').attributes('aria-invalid')).toBe('true');
    expect(save).not.toHaveBeenCalled();
  });

  it('saves the trimmed title with the chosen priority and clears the field', async () => {
    const save = vi.fn().mockResolvedValue(true);

    const wrapper = await submitWith(save, '  Buy milk ', 'high');

    expect(save).toHaveBeenCalledWith({ title: 'Buy milk', priority: 'high' });
    expect(wrapper.get('input').element.value).toBe('');
  });

  it('keeps the input when saving failed', async () => {
    const save = vi.fn().mockResolvedValue(false);

    const wrapper = await submitWith(save, 'Buy milk');

    expect(wrapper.get('input').element.value).toBe('Buy milk');
  });
});
