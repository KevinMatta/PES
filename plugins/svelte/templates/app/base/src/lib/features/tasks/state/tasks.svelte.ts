import { createTask, listTasks, setTaskDone } from '../data/tasks-api';
import type { NewTask, Task } from '../data/task.model';

/**
 * Single source of truth for the tasks feature (FE-002), as a rune-based class: no store library is
 * needed until state is shared across features. Failed calls are reported globally by `core/http`,
 * so this only keeps local state consistent.
 */
export class TasksStore {
  tasks = $state<Task[]>([]);
  loading = $state(true);
  readonly #controller = new AbortController();

  async load(): Promise<void> {
    try {
      this.tasks = await listTasks(this.#controller.signal);
    } catch {
      // already reported by core/http; the list stays empty
    } finally {
      if (!this.#controller.signal.aborted) {
        this.loading = false;
      }
    }
  }

  async add(task: NewTask): Promise<boolean> {
    try {
      this.tasks.push(await createTask(task));
      return true;
    } catch {
      return false; // already reported by core/http; the form keeps the user's input
    }
  }

  async toggle(id: number, done: boolean): Promise<void> {
    try {
      const updated = await setTaskDone(id, done);
      this.tasks = this.tasks.map((task) => (task.id === id ? updated : task));
    } catch {
      // already reported by core/http; the list keeps the previous state
    }
  }

  destroy(): void {
    this.#controller.abort();
  }
}
