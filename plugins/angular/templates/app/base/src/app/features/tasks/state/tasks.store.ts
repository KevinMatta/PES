import { Injectable, computed, inject, signal } from '@angular/core';

import { NewTask, Task } from '../data/task.model';
import { TasksApiService } from '../data/tasks-api.service';

/** The global HTTP interceptor already told the user; mutations keep the last known good state. */
const alreadyReported = (): void => {
  // intentionally empty: see doc comment
};

export type LoadStatus = 'idle' | 'loading' | 'ready' | 'failed';

interface TasksState {
  readonly status: LoadStatus;
  readonly tasks: readonly Task[];
}

/**
 * Single source of truth for the tasks feature. Components read the signals and call the
 * methods; only this store talks to the API service. HTTP errors are already reported to the
 * user by the global interceptor, so the store only tracks state. The HTTP observables complete
 * after one response, so subscribing here cannot leak.
 */
@Injectable({ providedIn: 'root' })
export class TasksStore {
  private readonly api = inject(TasksApiService);
  private readonly state = signal<TasksState>({ status: 'idle', tasks: [] });

  readonly tasks = computed(() => this.state().tasks);
  readonly status = computed(() => this.state().status);
  readonly openCount = computed(() => this.state().tasks.filter((task) => !task.done).length);

  load(): void {
    this.state.update((current) => ({ ...current, status: 'loading' }));
    this.api.list().subscribe({
      next: (tasks) => {
        this.state.set({ status: 'ready', tasks });
      },
      error: () => {
        this.state.update((current) => ({ ...current, status: 'failed' }));
      },
    });
  }

  add(newTask: NewTask): void {
    this.api.create(newTask).subscribe({
      next: (created) => {
        this.state.update((current) => ({ ...current, tasks: [...current.tasks, created] }));
      },
      error: alreadyReported,
    });
  }

  toggle(id: number): void {
    const task = this.state().tasks.find((candidate) => candidate.id === id);
    if (task === undefined) {
      return;
    }
    this.api.setDone(id, !task.done).subscribe({
      next: (updated) => {
        this.state.update((current) => ({
          ...current,
          tasks: current.tasks.map((candidate) => (candidate.id === id ? updated : candidate)),
        }));
      },
      error: alreadyReported,
    });
  }
}
