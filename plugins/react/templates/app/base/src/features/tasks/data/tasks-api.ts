import { request } from '../../../core/http/http-client';
import { parseTask, parseTaskList } from './task.model';
import type { NewTask, Task } from './task.model';

/** Typed access to the tasks endpoints. The only place in the feature that knows URLs. */
export function listTasks(signal?: AbortSignal): Promise<Task[]> {
  return request('/tasks', parseTaskList, signal === undefined ? {} : { signal });
}

export function createTask(task: NewTask): Promise<Task> {
  return request('/tasks', parseTask, { method: 'POST', body: task });
}

export function setTaskDone(id: number, done: boolean): Promise<Task> {
  return request(`/tasks/${String(id)}`, parseTask, { method: 'PATCH', body: { done } });
}
