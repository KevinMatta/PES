import { useId, useState } from 'react';
import type { SubmitEvent } from 'react';

import { MAX_TITLE_LENGTH, TASK_PRIORITIES, isTaskPriority } from '../data/task.model';
import type { NewTask, TaskPriority } from '../data/task.model';
import { validateTitle } from '../data/task-validation';

interface TaskFormProps {
  /** Resolves to `true` when the task was saved, so the form can reset itself. */
  readonly onSubmit: (task: NewTask) => Promise<boolean>;
}

/** Typed, validated form (FE-004) with a label per control and an announced error message. */
export function TaskForm({ onSubmit }: TaskFormProps) {
  const [title, setTitle] = useState('');
  const [priority, setPriority] = useState<TaskPriority>('medium');
  const [error, setError] = useState<string | null>(null);
  const titleId = useId();
  const priorityId = useId();
  const errorId = useId();

  async function handleSubmit(event: SubmitEvent<HTMLFormElement>) {
    event.preventDefault();
    const problem = validateTitle(title);
    setError(problem);
    if (problem !== null) {
      return;
    }
    if (await onSubmit({ title: title.trim(), priority })) {
      setTitle('');
    }
  }

  return (
    <form onSubmit={(event) => void handleSubmit(event)} noValidate>
      <div className="field">
        <label htmlFor={titleId}>Title</label>
        <input
          id={titleId}
          value={title}
          maxLength={MAX_TITLE_LENGTH + 20}
          aria-invalid={error !== null}
          aria-describedby={error === null ? undefined : errorId}
          onChange={(event) => {
            setTitle(event.target.value);
          }}
        />
        <p id={errorId} className="field-error" role="alert">
          {error}
        </p>
      </div>
      <div className="field">
        <label htmlFor={priorityId}>Priority</label>
        <select
          id={priorityId}
          value={priority}
          onChange={(event) => {
            if (isTaskPriority(event.target.value)) {
              setPriority(event.target.value);
            }
          }}
        >
          {TASK_PRIORITIES.map((option) => (
            <option key={option} value={option}>
              {option}
            </option>
          ))}
        </select>
      </div>
      <button type="submit">Add task</button>
    </form>
  );
}
