import { useCallback, useEffect, useState } from 'react';

import { createTask, listTasks, setTaskDone } from '../data/tasks-api';
import type { NewTask, Task } from '../data/task.model';

export interface TasksState {
  readonly tasks: readonly Task[];
  readonly loading: boolean;
  readonly add: (task: NewTask) => Promise<boolean>;
  readonly toggle: (id: number, done: boolean) => Promise<void>;
}

/**
 * Single source of truth for the tasks feature (FE-002). Failed calls are reported globally by
 * `core/http`, so this hook only keeps local state consistent.
 */
export function useTasks(): TasksState {
  const [tasks, setTasks] = useState<readonly Task[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    const controller = new AbortController();
    void (async () => {
      try {
        setTasks(await listTasks(controller.signal));
      } catch {
        // already reported by core/http; the list stays empty
      } finally {
        if (!controller.signal.aborted) {
          setLoading(false);
        }
      }
    })();
    return () => {
      controller.abort();
    };
  }, []);

  const add = useCallback(async (task: NewTask) => {
    try {
      const created = await createTask(task);
      setTasks((current) => [...current, created]);
      return true;
    } catch {
      return false; // already reported by core/http; the form keeps the user's input
    }
  }, []);

  const toggle = useCallback(async (id: number, done: boolean) => {
    try {
      const updated = await setTaskDone(id, done);
      setTasks((current) => current.map((task) => (task.id === id ? updated : task)));
    } catch {
      // already reported by core/http; the list keeps the previous state
    }
  }, []);

  return { tasks, loading, add, toggle };
}
