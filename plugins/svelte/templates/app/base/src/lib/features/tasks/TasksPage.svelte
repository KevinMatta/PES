<script lang="ts">
  import { onMount } from 'svelte';

  import type { NewTask } from './data/task.model';
  import EmptyState from '../../shared/ui/EmptyState.svelte';
  import { TasksStore } from './state/tasks.svelte';
  import TaskForm from './ui/TaskForm.svelte';
  import TaskList from './ui/TaskList.svelte';

  const store = new TasksStore();

  onMount(() => {
    void store.load();
    return () => {
      store.destroy();
    };
  });
</script>

<h1>Tasks</h1>
<TaskForm save={(task: NewTask) => store.add(task)} />
{#if store.loading}
  <p role="status">Loading tasks...</p>
{:else if store.tasks.length === 0}
  <EmptyState title="No tasks yet">
    <p>Add your first task above.</p>
  </EmptyState>
{:else}
  <TaskList
    tasks={store.tasks}
    ontoggle={(id: number, done: boolean) => {
      void store.toggle(id, done);
    }}
  />
{/if}
