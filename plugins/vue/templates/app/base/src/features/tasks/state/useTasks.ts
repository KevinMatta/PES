import { onMounted, onUnmounted, readonly, ref } from 'vue';

import { createTask, listTasks, setTaskDone } from '../data/tasks-api';
import type { NewTask, Task } from '../data/task.model';

/**
 * Single source of truth for the tasks feature (FE-002), kept in a composable: no store library is
 * needed until state is shared across features. Failed calls are reported globally by `core/http`,
 * so this only keeps local state consistent.
 */
export function useTasks() {
  const tasks = ref<Task[]>([]);
  const loading = ref(true);
  const controller = new AbortController();

  async function load(): Promise<void> {
    try {
      tasks.value = await listTasks(controller.signal);
    } catch {
      // already reported by core/http; the list stays empty
    } finally {
      if (!controller.signal.aborted) {
        loading.value = false;
      }
    }
  }

  async function add(task: NewTask): Promise<boolean> {
    try {
      tasks.value.push(await createTask(task));
      return true;
    } catch {
      return false; // already reported by core/http; the form keeps the user's input
    }
  }

  async function toggle(id: number, done: boolean): Promise<void> {
    try {
      const updated = await setTaskDone(id, done);
      tasks.value = tasks.value.map((task) => (task.id === id ? updated : task));
    } catch {
      // already reported by core/http; the list keeps the previous state
    }
  }

  onMounted(() => {
    void load();
  });
  onUnmounted(() => {
    controller.abort();
  });

  return { tasks: readonly(tasks), loading: readonly(loading), add, toggle };
}
