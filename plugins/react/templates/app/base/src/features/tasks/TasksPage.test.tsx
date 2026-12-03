import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { describe, expect, it, vi } from 'vitest';

import { TasksPage } from './TasksPage';

const existing = { id: 1, title: 'Write tests', priority: 'high', done: false };

function json(body: unknown): Response {
  return new Response(JSON.stringify(body));
}

describe('TasksPage', () => {
  it('shows the empty state when the server has no tasks', async () => {
    vi.stubGlobal('fetch', vi.fn().mockResolvedValue(json([])));
    render(<TasksPage />);

    expect(await screen.findByRole('heading', { name: 'No tasks yet' })).toBeInTheDocument();
  });

  it('loads tasks, adds one and toggles it', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(json([existing]))
      .mockResolvedValueOnce(json({ id: 2, title: 'Buy milk', priority: 'medium', done: false }))
      .mockResolvedValueOnce(json({ ...existing, done: true }));
    vi.stubGlobal('fetch', fetchMock);
    const user = userEvent.setup();
    render(<TasksPage />);

    expect(await screen.findByRole('checkbox', { name: /Write tests/ })).toBeInTheDocument();

    await user.type(screen.getByLabelText('Title'), 'Buy milk');
    await user.click(screen.getByRole('button', { name: 'Add task' }));
    expect(await screen.findByRole('checkbox', { name: /Buy milk/ })).toBeInTheDocument();

    await user.click(screen.getByRole('checkbox', { name: /Write tests/ }));
    expect(
      await screen.findByRole('checkbox', { name: /Write tests/, checked: true }),
    ).toBeInTheDocument();
  });
});
