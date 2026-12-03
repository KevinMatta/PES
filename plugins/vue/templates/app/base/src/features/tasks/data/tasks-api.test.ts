import { describe, expect, it, vi } from 'vitest';

import { createTask, listTasks, setTaskDone } from './tasks-api';

const task = { id: 7, title: 'Write tests', priority: 'low', done: false };

function stubFetch(body: unknown) {
  const fetchMock = vi.fn().mockResolvedValue(new Response(JSON.stringify(body)));
  vi.stubGlobal('fetch', fetchMock);
  return fetchMock;
}

describe('tasks api', () => {
  it('lists tasks with GET /tasks', async () => {
    const fetchMock = stubFetch([task]);

    await expect(listTasks()).resolves.toEqual([task]);
    expect(fetchMock).toHaveBeenCalledWith(
      '/api/tasks',
      expect.objectContaining({ method: 'GET' }),
    );
  });

  it('creates a task with POST /tasks', async () => {
    const fetchMock = stubFetch(task);

    await createTask({ title: 'Write tests', priority: 'low' });

    expect(fetchMock).toHaveBeenCalledWith(
      '/api/tasks',
      expect.objectContaining({
        method: 'POST',
        body: JSON.stringify({ title: 'Write tests', priority: 'low' }),
      }),
    );
  });

  it('toggles completion with PATCH /tasks/:id', async () => {
    const fetchMock = stubFetch({ ...task, done: true });

    await expect(setTaskDone(7, true)).resolves.toMatchObject({ done: true });
    expect(fetchMock).toHaveBeenCalledWith(
      '/api/tasks/7',
      expect.objectContaining({ method: 'PATCH', body: '{"done":true}' }),
    );
  });
});
