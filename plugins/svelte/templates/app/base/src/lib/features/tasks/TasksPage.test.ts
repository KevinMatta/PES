import { describe, expect, it, vi } from 'vitest';

import { render, tick, type } from '../../../test/render';
import TasksPage from './TasksPage.svelte';

const existing = { id: 1, title: 'Write tests', priority: 'high', done: false };

function json(body: unknown): Response {
  return new Response(JSON.stringify(body));
}

describe('TasksPage', () => {
  it('shows the empty state when the server has no tasks', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(json([])));
    const container = render(TasksPage, {});

    await vi.waitFor(() => {
      expect(container.querySelector('h2')?.textContent).toBe('No tasks yet');
    });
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
    const container = render(TasksPage, {});
    await vi.waitFor(() => {
      expect(container.textContent).toContain('Write tests');
    });

    await type(container.querySelector('input')!, 'Buy milk');
    container.querySelector('form')!.dispatchEvent(new SubmitEvent('submit', { cancelable: true }));
    await vi.waitFor(() => {
      expect(container.textContent).toContain('Buy milk');
    });

    container.querySelector<HTMLInputElement>('input[type="checkbox"]')!.click();
    await vi.waitFor(() => {
      expect(container.querySelector<HTMLInputElement>('input[type="checkbox"]')!.checked).toBe(
        true,
      );
    });
    await tick();
  });
});
