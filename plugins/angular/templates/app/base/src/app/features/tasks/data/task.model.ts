export type TaskPriority = 'low' | 'medium' | 'high';

export interface Task {
  readonly id: number;
  readonly title: string;
  readonly priority: TaskPriority;
  readonly done: boolean;
}

/** Payload to create a task; the server assigns `id` and `done`. */
export type NewTask = Pick<Task, 'title' | 'priority'>;

export const TASK_PRIORITIES: readonly TaskPriority[] = ['low', 'medium', 'high'];
