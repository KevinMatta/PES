import { useCallback } from 'react';

import { useResource } from '../../../core/hooks/use-resource';
import { orReported } from '../../../core/http/or-reported';
import { createTask, listTasks, setTaskDone } from '../data/tasks-api';
import type { NewTask, Task } from '../data/task.model';

export interface TasksState {
  readonly tasks: readonly Task[];
  readonly loading: boolean;
  readonly add: (task: NewTask) => Promise<boolean>;
  readonly toggle: (id: number, done: boolean) => Promise<void>;
}

const NO_TASKS: readonly Task[] = [];

export function useTasks(): TasksState {
  const { data: tasks, loading, setData } = useResource<readonly Task[]>(listTasks, NO_TASKS);

  const add = useCallback(
    async (task: NewTask) => {
      const created = await orReported(createTask(task));
      if (created === null) {
        return false;
      }
      setData((current) => [...current, created]);
      return true;
    },
    [setData],
  );

  const toggle = useCallback(
    async (id: number, done: boolean) => {
      const updated = await orReported(setTaskDone(id, done));
      if (updated !== null) {
        setData((current) => current.map((task) => (task.id === id ? updated : task)));
      }
    },
    [setData],
  );

  return { tasks, loading, add, toggle };
}
