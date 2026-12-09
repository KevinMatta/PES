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

  it('does not stay loading when the tasks cannot be fetched', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('offline')));
    render(<TasksPage />);

    expect(await screen.findByRole('heading', { name: 'No tasks yet' })).toBeInTheDocument();
    expect(screen.queryByText('Loading tasks...')).not.toBeInTheDocument();
  });

  it('keeps what the user typed when the server rejects the new task', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(json([]))
      .mockResolvedValueOnce(new Response('{}', { status: 500 }));
    vi.stubGlobal('fetch', fetchMock);
    const user = userEvent.setup();
    render(<TasksPage />);

    await user.type(screen.getByLabelText('Title'), 'Buy milk');
    await user.click(screen.getByRole('button', { name: 'Add task' }));

    expect(fetchMock).toHaveBeenCalledTimes(2);
    expect(screen.getByLabelText('Title')).toHaveValue('Buy milk');
    expect(screen.queryByRole('checkbox')).not.toBeInTheDocument();
  });

  it('leaves a task unchanged when the update fails', async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(json([existing]))
      .mockResolvedValueOnce(new Response('{}', { status: 404 }));
    vi.stubGlobal('fetch', fetchMock);
    const user = userEvent.setup();
    render(<TasksPage />);

    await user.click(await screen.findByRole('checkbox', { name: /Write tests/ }));

    expect(fetchMock).toHaveBeenCalledTimes(2);
    expect(screen.getByRole('checkbox', { name: /Write tests/ })).not.toBeChecked();
  });

  it('cancels the request when the page is closed', () => {
    let signal: AbortSignal | null | undefined;
    vi.stubGlobal(
      'fetch',
      vi.fn((_url: string, init: RequestInit) => {
        signal = init.signal;
        return Promise.resolve(json([existing]));
      }),
    );
    const view = render(<TasksPage />);

    view.unmount();

    expect(signal?.aborted).toBe(true);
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
