import { EmptyState } from '../../shared/ui/EmptyState';
import { useTasks } from './state/use-tasks';
import { TaskForm } from './ui/TaskForm';
import { TaskList } from './ui/TaskList';

/** Container: wires state to the presentational components. Loaded lazily by the router. */
export function TasksPage() {
  const { tasks, loading, add, toggle } = useTasks();

  return (
    <>
      <h1>Tasks</h1>
      <TaskForm onSubmit={add} />
      {loading ? <p role="status">Loading tasks...</p> : null}
      {!loading && tasks.length === 0 ? (
        <EmptyState title="No tasks yet">Add your first task above.</EmptyState>
      ) : null}
      {tasks.length > 0 ? (
        <TaskList
          tasks={tasks}
          onToggle={(id, done) => {
            void toggle(id, done);
          }}
        />
      ) : null}
    </>
  );
}
