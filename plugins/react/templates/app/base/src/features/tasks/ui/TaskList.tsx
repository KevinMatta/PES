import type { Task } from '../data/task.model';

interface TaskListProps {
  readonly tasks: readonly Task[];
  readonly onToggle: (id: number, done: boolean) => void;
}

/** Presentational list: renders tasks and reports toggles, nothing else. */
export function TaskList({ tasks, onToggle }: TaskListProps) {
  return (
    <ul className="task-list" aria-label="Tasks">
      {tasks.map((task) => (
        <li key={task.id}>
          <label className={task.done ? 'task-done' : undefined}>
            <input
              type="checkbox"
              checked={task.done}
              onChange={(event) => {
                onToggle(task.id, event.target.checked);
              }}
            />{' '}
            {task.title} ({task.priority})
          </label>
        </li>
      ))}
    </ul>
  );
}
