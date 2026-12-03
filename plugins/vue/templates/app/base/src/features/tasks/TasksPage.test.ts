import { flushPromises, mount } from '@vue/test-utils';
import { describe, expect, it, vi } from 'vitest';

import TasksPage from './TasksPage.vue';

const existing = { id: 1, title: 'Write tests', priority: 'high', done: false };

function json(body: unknown): Response {
  return new Response(JSON.stringify(body));
}

describe('TasksPage', () => {
  it('shows the empty state when the server has no tasks', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(json([])));
    const wrapper = mount(TasksPage);
    await flushPromises();

    expect(wrapper.get('h2').text()).toBe('No tasks yet');
  });

  it('loads tasks, adds one and toggles it', async () => {
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValueOnce(json([existing]))
        .mockResolvedValueOnce(json({ id: 2, title: 'Buy milk', priority: 'medium', done: false }))
        .mockResolvedValueOnce(json({ ...existing, done: true })),
    );
    const wrapper = mount(TasksPage);
    await flushPromises();
    expect(wrapper.text()).toContain('Write tests');

    await wrapper.get('input').setValue('Buy milk');
    await wrapper.get('form').trigger('submit');
    await flushPromises();
    expect(wrapper.text()).toContain('Buy milk');

    await wrapper.findAll<HTMLInputElement>('input[type="checkbox"]')[0]?.setValue(true);
    await flushPromises();
    expect(wrapper.findAll<HTMLInputElement>('input[type="checkbox"]')[0]?.element.checked).toBe(
      true,
    );
  });
});
