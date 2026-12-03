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

export const MAX_TITLE_LENGTH = 100;

export function isTaskPriority(value: unknown): value is TaskPriority {
  return TASK_PRIORITIES.some((priority) => priority === value);
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === 'object' && value !== null;
}

/** Runtime check of an API payload (FE-006): throws when the shape is not a Task. */
export function parseTask(data: unknown): Task {
  if (
    !isRecord(data) ||
    typeof data['id'] !== 'number' ||
    typeof data['title'] !== 'string' ||
    !isTaskPriority(data['priority']) ||
    typeof data['done'] !== 'boolean'
  ) {
    throw new TypeError('Unexpected task payload');
  }
  return { id: data['id'], title: data['title'], priority: data['priority'], done: data['done'] };
}

export function parseTaskList(data: unknown): Task[] {
  if (!Array.isArray(data)) {
    throw new TypeError('Unexpected task list payload');
  }
  return data.map(parseTask);
}
