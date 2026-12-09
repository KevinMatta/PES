export type TaskPriority = 'low' | 'medium' | 'high';

export interface Task {
  readonly id: number;
  readonly title: string;
  readonly priority: TaskPriority;
  readonly done: boolean;
}

export type NewTask = Pick<Task, 'title' | 'priority'>;

export const TASK_PRIORITIES: readonly TaskPriority[] = ['low', 'medium', 'high'];
